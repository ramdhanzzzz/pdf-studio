// Job runner: menjalankan operasi PDF di thread pekerja sehingga UI thread tidak pernah terblokir.
//
// Desain:
// - SATU thread pekerja yang hidup selama runner ada; menerima pekerjaan lewat `mpsc` dan
//   mengirim hasil kembali lewat `mpsc`. Tidak ada state yang dibagi dengan mutex.
// - Antrean ada di sisi UI (VecDeque): pekerjaan baru yang masuk saat ada job berjalan berstatus `Queued`
//   dan baru dikirim ke pekerja setelah job sebelumnya selesai. Antrean bisa diisi hingga `MAX_QUEUE`
//   dan item yang masih antre bisa dihapus (itu BUKAN membatalkan job yang sedang berjalan).
// - Pekerjaan identik (kunci sama) yang masih antre/berjalan ditolak (`Duplicate`): klik beruntun
//   pada tombol eksekusi tidak menjalankan operasi yang sama berulang kali.
// - Panic di pekerja ditangkap (`catch_unwind`): job berstatus `Failed` dan pekerja tetap hidup untuk job berikutnya.
// - Pesan error backend diteruskan APA ADANYA (string asli) ke `JobInfo::message`.
// - TIDAK ada pembatalan untuk job yang sedang berjalan: backend sinkron dan tidak punya titik pembatalan.
// - Progres hanya "berjalan" (indeterminate): backend belum melaporkan kemajuan.
use crate::tools::{run_job, JobSpec};
use eframe::egui::Context;
use std::collections::VecDeque;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Batas pekerjaan yang boleh menunggu di antrean (di luar yang sedang berjalan).
pub const MAX_QUEUE: usize = 10;
/// Jumlah hasil selesai yang disimpan untuk ditampilkan.
pub const MAX_FINISHED: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct JobId(pub u64);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JobState {
    Idle,
    Queued,
    Running,
    Success,
    Failed,
}

type TaskFn = Box<dyn FnOnce() -> Result<String, String> + Send + 'static>;

enum JobWork {
    Spec(JobSpec),
    Task(TaskFn),
}

/// Permintaan job. Dibuat dari `JobSpec` (operasi backend) atau dari closure umum (`task`).
pub struct JobRequest {
    pub title: String,
    pub key: String,
    pub output: Option<PathBuf>,
    pub output_files: Vec<PathBuf>,
    /// Spec asli untuk menghitung file keluaran nyata setelah job sukses (termasuk job `task`
    /// yang membungkus operasi backend, mis. konfirmasi Timpa multi-output).
    output_spec: Option<JobSpec>,
    pub sources: Vec<PathBuf>,
    work: JobWork,
}

impl JobRequest {
    /// Kunci duplikat = representasi Debug spec (parameter identik ⇒ operasi identik).
    pub fn from_spec(title: impl Into<String>, spec: JobSpec) -> Self {
        let key = format!("{spec:?}");
        let output = spec.output_target();
        let output_files = spec
            .output_file()
            .map(|p| vec![p.to_path_buf()])
            .unwrap_or_default();
        let sources = spec.input_paths().into_iter().map(PathBuf::from).collect();
        Self {
            title: title.into(),
            key,
            output,
            output_files,
            output_spec: Some(spec.clone()),
            sources,
            work: JobWork::Spec(spec),
        }
    }

    /// Pekerjaan umum (mis. persiapan sebelum operasi backend). `key` menentukan deteksi duplikat.
    pub fn task(
        title: impl Into<String>,
        key: impl Into<String>,
        f: impl FnOnce() -> Result<String, String> + Send + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            key: key.into(),
            output: None,
            output_files: Vec::new(),
            output_spec: None,
            sources: Vec::new(),
            work: JobWork::Task(Box::new(f)),
        }
    }

    pub fn with_output(mut self, p: PathBuf) -> Self {
        self.output = Some(p);
        self
    }

    /// Untuk job `task` yang menjalankan `JobSpec`: file keluaran nyata dihitung setelah sukses.
    pub fn with_output_spec(mut self, spec: JobSpec) -> Self {
        self.output_spec = Some(spec);
        self
    }

    pub fn with_sources(mut self, paths: Vec<PathBuf>) -> Self {
        self.sources = paths;
        self
    }

    /// Ganti kunci deteksi duplikat (mis. kunci tetap per tombol).
    pub fn with_key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }
}

#[derive(Clone, Debug)]
pub struct JobInfo {
    pub id: JobId,
    pub title: String,
    pub key: String,
    pub state: JobState,
    pub output: Option<PathBuf>,
    /// File keluaran nyata (diisi setelah sukses; multi-output dilengkapi di worker thread).
    pub output_files: Vec<PathBuf>,
    pub sources: Vec<PathBuf>,
    pub submitted: Instant,
    pub started: Option<Instant>,
    /// Lama eksekusi di pekerja (hanya bila sudah selesai).
    pub elapsed: Option<Duration>,
    /// Pesan sukses dari backend, ATAU pesan error asli dari backend / pesan panic.
    pub message: Option<String>,
    /// Pekerja mengalami panic (bukan error backend biasa).
    pub panicked: bool,
}

impl JobInfo {
    pub fn is_active(&self) -> bool {
        matches!(self.state, JobState::Queued | JobState::Running)
    }
    pub fn is_finished(&self) -> bool {
        matches!(self.state, JobState::Success | JobState::Failed)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SubmitOutcome {
    Accepted(JobId),
    /// Operasi identik masih antre/berjalan; tidak ditambahkan lagi.
    Duplicate(JobId),
    QueueFull,
}

pub type Executor = Arc<dyn Fn(JobSpec) -> Result<String, String> + Send + Sync>;

enum Outcome {
    Ok(String),
    Err(String),
    Panic(String),
}

struct WorkerRequest {
    id: JobId,
    work: JobWork,
    output_spec: Option<JobSpec>,
}

struct WorkerEvent {
    id: JobId,
    outcome: Outcome,
    elapsed: Duration,
    output_files: Vec<PathBuf>,
}

fn payload_string(p: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = p.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = p.downcast_ref::<String>() {
        s.clone()
    } else {
        "penyebab tidak diketahui".to_string()
    }
}

pub struct JobRunner {
    exec: Executor,
    ctx: Option<Context>,
    tx: Option<Sender<WorkerRequest>>,
    ev_tx: Sender<WorkerEvent>,
    ev_rx: Receiver<WorkerEvent>,
    next_id: u64,
    jobs: Vec<JobInfo>,
    pending: VecDeque<(JobId, JobWork, Option<JobSpec>)>,
    running: Option<JobId>,
    worker: Option<JoinHandle<()>>,
    worker_done: Arc<AtomicBool>,
    shutting_down: bool,
}

impl JobRunner {
    /// Runner dengan backend asli (`tools::run_job`).
    pub fn new(ctx: Option<Context>) -> Self {
        Self::with_executor(ctx, Arc::new(run_job))
    }

    /// Runner dengan executor kustom (dipakai tes untuk mensimulasikan pekerjaan lambat/gagal/panic).
    pub fn with_executor(ctx: Option<Context>, exec: Executor) -> Self {
        crate::cleanup::reset_for_new_app();
        let (ev_tx, ev_rx) = channel();
        let mut r = Self {
            exec,
            ctx,
            tx: None,
            ev_tx,
            ev_rx,
            next_id: 1,
            jobs: Vec::new(),
            pending: VecDeque::new(),
            running: None,
            worker: None,
            worker_done: Arc::new(AtomicBool::new(false)),
            shutting_down: false,
        };
        r.spawn_worker();
        r
    }

    fn spawn_worker(&mut self) {
        let (tx, rx) = channel::<WorkerRequest>();
        let exec = Arc::clone(&self.exec);
        let ev_tx = self.ev_tx.clone();
        let ctx = self.ctx.clone();
        let worker_done = Arc::new(AtomicBool::new(false));
        let done_flag = Arc::clone(&worker_done);
        let spawned = std::thread::Builder::new()
            .name("pdfstudio-worker".into())
            .spawn(move || {
                struct DoneOnExit(Arc<AtomicBool>);
                impl Drop for DoneOnExit {
                    fn drop(&mut self) {
                        self.0.store(true, Ordering::SeqCst);
                    }
                }
                let _done = DoneOnExit(done_flag);
                for req in rx {
                    let t0 = Instant::now();
                    let spec_for_outputs = match &req.work {
                        JobWork::Spec(s) => Some(s.clone()),
                        JobWork::Task(_) => req.output_spec.clone(),
                    };
                    let result = catch_unwind(AssertUnwindSafe(|| match req.work {
                        JobWork::Spec(spec) => exec(spec),
                        JobWork::Task(f) => f(),
                    }));
                    let output_files = match &result {
                        Ok(Ok(_)) => spec_for_outputs
                            .as_ref()
                            .map(|s| s.produced_output_files())
                            .unwrap_or_default(),
                        _ => Vec::new(),
                    };
                    let outcome = match result {
                        Ok(Ok(m)) => Outcome::Ok(m),
                        Ok(Err(e)) => Outcome::Err(e),
                        Err(p) => Outcome::Panic(payload_string(p)),
                    };
                    if ev_tx
                        .send(WorkerEvent {
                            id: req.id,
                            outcome,
                            elapsed: t0.elapsed(),
                            output_files,
                        })
                        .is_err()
                    {
                        break; // runner sudah dibuang
                    }
                    if let Some(c) = &ctx {
                        c.request_repaint();
                    }
                }
            });
        match spawned {
            Ok(handle) => {
                self.tx = Some(tx);
                self.worker = Some(handle);
                self.worker_done = worker_done;
            }
            Err(_) => {
                self.tx = None;
                self.worker = None;
            }
        }
    }

    /// Dipanggil saat aplikasi ditutup: hentikan proses anak yang masih aktif
    /// (Tesseract/LibreOffice/Argos), beri pekerja waktu singkat untuk
    /// membersihkan staging/temp, lalu gabungkan thread pekerja bila selesai.
    pub fn shutdown(&mut self, wait: Duration) {
        if self.shutting_down {
            return;
        }
        self.shutting_down = true;
        crate::cleanup::begin_shutdown();
        self.pending.clear();
        self.running = None;
        for job in &mut self.jobs {
            if job.is_active() {
                job.state = JobState::Failed;
                job.message = Some("Operasi dibatalkan karena aplikasi ditutup.".into());
            }
        }
        self.tx.take();
        let deadline = Instant::now() + wait;
        loop {
            crate::proc_guard::terminate_children();
            if self.worker_done.load(Ordering::SeqCst) || Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        if self.worker_done.load(Ordering::SeqCst) {
            if let Some(handle) = self.worker.take() {
                let _ = handle.join();
            }
        }
        // Job Object diberi kesempatan untuk membuat daftar anak kosong dan
        // semua handle turunan dilepas sebelum staging/temp dihapus.
        for _ in 0..20 {
            let remaining = crate::proc_guard::terminate_children();
            if remaining == 0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    // ---------- kueri ----------

    /// Daftar untuk ditampilkan: berjalan, antre (urutan masuk), lalu hasil selesai (terbaru dulu).
    pub fn jobs(&self) -> Vec<&JobInfo> {
        let mut v: Vec<&JobInfo> = Vec::new();
        v.extend(self.jobs.iter().filter(|j| j.state == JobState::Running));
        v.extend(self.jobs.iter().filter(|j| j.state == JobState::Queued));
        v.extend(self.jobs.iter().rev().filter(|j| j.is_finished()));
        v
    }

    pub fn get(&self, id: JobId) -> Option<&JobInfo> {
        self.jobs.iter().find(|j| j.id == id)
    }

    pub fn is_busy(&self) -> bool {
        self.jobs.iter().any(|j| j.is_active())
    }

    pub fn running_count(&self) -> usize {
        self.jobs
            .iter()
            .filter(|j| j.state == JobState::Running)
            .count()
    }

    pub fn queued_count(&self) -> usize {
        self.jobs
            .iter()
            .filter(|j| j.state == JobState::Queued)
            .count()
    }

    /// Status ringkas keseluruhan: Running > Queued > status job selesai terakhir > Idle.
    pub fn overall(&self) -> JobState {
        if self.running_count() > 0 {
            JobState::Running
        } else if self.queued_count() > 0 {
            JobState::Queued
        } else {
            self.jobs
                .iter()
                .rev()
                .find(|j| j.is_finished())
                .map(|j| j.state)
                .unwrap_or(JobState::Idle)
        }
    }

    /// Apakah ada job (antre/berjalan) dengan kunci ini? (untuk menonaktifkan tombol).
    pub fn is_key_active(&self, key: &str) -> bool {
        self.jobs.iter().any(|j| j.is_active() && j.key == key)
    }

    // ---------- aksi ----------

    pub fn submit(&mut self, req: JobRequest) -> SubmitOutcome {
        if self.shutting_down {
            return SubmitOutcome::QueueFull;
        }
        if let Some(j) = self.jobs.iter().find(|j| j.is_active() && j.key == req.key) {
            return SubmitOutcome::Duplicate(j.id);
        }
        if self.queued_count() >= MAX_QUEUE {
            return SubmitOutcome::QueueFull;
        }
        let id = JobId(self.next_id);
        self.next_id += 1;
        self.jobs.push(JobInfo {
            id,
            title: req.title,
            key: req.key,
            state: JobState::Queued,
            output: req.output,
            output_files: req.output_files,
            sources: req.sources,
            submitted: Instant::now(),
            started: None,
            elapsed: None,
            message: None,
            panicked: false,
        });
        self.pending.push_back((id, req.work, req.output_spec));
        self.dispatch();
        SubmitOutcome::Accepted(id)
    }

    /// Hapus job yang MASIH antre. Job yang sudah berjalan tidak bisa dibatalkan (mengembalikan false).
    pub fn remove_queued(&mut self, id: JobId) -> bool {
        let Some(pos) = self.pending.iter().position(|(i, _, _)| *i == id) else {
            return false;
        };
        self.pending.remove(pos);
        self.jobs.retain(|j| j.id != id);
        true
    }

    /// Buang satu hasil selesai dari daftar.
    pub fn dismiss(&mut self, id: JobId) {
        self.jobs.retain(|j| !(j.id == id && j.is_finished()));
    }

    pub fn dismiss_finished(&mut self) {
        self.jobs.retain(|j| !j.is_finished());
    }

    /// Ambil hasil dari pekerja (non-blocking) dan kirim job berikutnya. Panggil sekali per frame.
    /// Mengembalikan id job yang baru selesai pada pemanggilan ini.
    pub fn poll(&mut self) -> Vec<JobId> {
        if self.shutting_down {
            self.pending.clear();
            return Vec::new();
        }
        let mut done = Vec::new();
        while let Ok(ev) = self.ev_rx.try_recv() {
            if let Some(j) = self.jobs.iter_mut().find(|j| j.id == ev.id) {
                j.elapsed = Some(ev.elapsed);
                match ev.outcome {
                    Outcome::Ok(m) => {
                        j.state = JobState::Success;
                        j.message = Some(m);
                        if !ev.output_files.is_empty() {
                            j.output_files = ev.output_files;
                        }
                    }
                    Outcome::Err(e) => {
                        j.state = JobState::Failed;
                        j.message = Some(e); // pesan backend asli, tidak diubah
                    }
                    Outcome::Panic(p) => {
                        j.state = JobState::Failed;
                        j.panicked = true;
                        j.message = Some(format!(
                            "Terjadi kesalahan internal saat memproses (panic): {p}"
                        ));
                    }
                }
            }
            if self.running == Some(ev.id) {
                self.running = None;
            }
            done.push(ev.id);
        }
        self.trim_finished();
        self.dispatch();
        done
    }

    fn trim_finished(&mut self) {
        let finished: Vec<JobId> = self
            .jobs
            .iter()
            .filter(|j| j.is_finished())
            .map(|j| j.id)
            .collect();
        if finished.len() > MAX_FINISHED {
            let drop: Vec<JobId> = finished
                .iter()
                .take(finished.len() - MAX_FINISHED)
                .copied()
                .collect();
            self.jobs.retain(|j| !drop.contains(&j.id));
        }
    }

    /// Kirim job berikutnya ke pekerja bila pekerja sedang menganggur.
    fn dispatch(&mut self) {
        if self.shutting_down || self.running.is_some() {
            return;
        }
        let Some((id, work, output_spec)) = self.pending.pop_front() else {
            return;
        };
        let mut work = Some(work);
        for attempt in 0..2 {
            if self.tx.is_none() {
                self.spawn_worker();
            }
            let req = WorkerRequest {
                id,
                work: work.take().expect("work tersedia"),
                output_spec: output_spec.clone(),
            };
            match self.tx.as_ref().map(|t| t.send(req)) {
                Some(Ok(())) => {
                    self.running = Some(id);
                    if let Some(j) = self.jobs.iter_mut().find(|j| j.id == id) {
                        j.state = JobState::Running;
                        j.started = Some(Instant::now());
                    }
                    return;
                }
                Some(Err(e)) => {
                    // pekerja mati: ambil kembali pekerjaan, buat pekerja baru, coba sekali lagi
                    work = Some(e.0.work);
                    self.tx = None;
                }
                None => break,
            }
            let _ = attempt;
        }
        if let Some(j) = self.jobs.iter_mut().find(|j| j.id == id) {
            j.state = JobState::Failed;
            j.message =
                Some("Thread pekerja tidak dapat dijalankan; operasi tidak dilakukan.".to_string());
        }
    }
}

/// Baris pertama pesan (untuk ringkasan di toast/panel).
pub fn first_line(s: &str) -> &str {
    s.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("")
}

/// Ringkasan: dua baris pertama yang tidak kosong digabung (pesan backend sering memecah kalimat ke baris berikutnya,
/// mis. "Berhasil: ... di:" + path). Pesan lengkap tetap tersedia utuh di JobInfo::message.
pub fn summary_text(s: &str) -> String {
    s.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(2)
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    fn spec(n: &str) -> JobSpec {
        JobSpec::Validate {
            input: PathBuf::from(n),
        }
    }

    fn wait_until(r: &mut JobRunner, what: &str, mut cond: impl FnMut(&JobRunner) -> bool) {
        let t0 = Instant::now();
        loop {
            r.poll();
            if cond(r) {
                return;
            }
            assert!(
                t0.elapsed() < Duration::from_secs(15),
                "timeout menunggu: {what}"
            );
            std::thread::sleep(Duration::from_millis(3));
        }
    }

    fn sleepy(ms: u64) -> Executor {
        Arc::new(move |s| {
            std::thread::sleep(Duration::from_millis(ms));
            Ok(format!("ok {s:?}"))
        })
    }

    #[test]
    fn shutdown_rejects_new_jobs_and_clears_queue() {
        let mut r = JobRunner::with_executor(None, sleepy(20));
        let first = match r.submit(JobRequest::from_spec("Berjalan", spec("a.pdf"))) {
            SubmitOutcome::Accepted(id) => id,
            other => panic!("unexpected first submit: {other:?}"),
        };
        let _ = r.submit(JobRequest::from_spec("Antrean", spec("b.pdf")));
        r.shutdown(std::time::Duration::from_millis(100));

        assert_eq!(
            r.submit(JobRequest::from_spec("Setelah tutup", spec("c.pdf"))),
            SubmitOutcome::QueueFull
        );
        assert!(r.pending.is_empty(), "queued work must be cleared");
        assert_eq!(r.running, None);
        assert!(r.get(first).is_some());
    }

    #[test]
    fn success_flow_idle_running_success() {
        let mut r = JobRunner::with_executor(None, sleepy(80));
        assert_eq!(r.overall(), JobState::Idle);
        let id = match r.submit(JobRequest::from_spec("Validasi", spec("a.pdf"))) {
            SubmitOutcome::Accepted(id) => id,
            o => panic!("{o:?}"),
        };
        assert_eq!(r.overall(), JobState::Running);
        assert_eq!(r.get(id).unwrap().state, JobState::Running);
        wait_until(&mut r, "selesai", |r| !r.is_busy());
        let j = r.get(id).unwrap();
        assert_eq!(j.state, JobState::Success);
        assert!(j.message.as_deref().unwrap().starts_with("ok "));
        assert!(j.elapsed.unwrap() >= Duration::from_millis(70));
        assert_eq!(r.overall(), JobState::Success);
    }

    #[test]
    fn backend_error_message_is_forwarded_verbatim() {
        let original = "Gagal membuka PDF 'x.pdf': berkas tidak ditemukan\nBaris kedua dengan detail & simbol <>";
        let exec: Executor = Arc::new(move |_| Err(original.to_string()));
        let mut r = JobRunner::with_executor(None, exec);
        let id = match r.submit(JobRequest::from_spec("Kompres", spec("x.pdf"))) {
            SubmitOutcome::Accepted(id) => id,
            o => panic!("{o:?}"),
        };
        wait_until(&mut r, "gagal", |r| !r.is_busy());
        let j = r.get(id).unwrap();
        assert_eq!(j.state, JobState::Failed);
        assert_eq!(
            j.message.as_deref(),
            Some(original),
            "pesan error harus persis sama"
        );
        assert!(!j.panicked);
        assert_eq!(r.overall(), JobState::Failed);
    }

    #[test]
    fn real_backend_error_is_forwarded_through_run_job() {
        // executor asli: file tidak ada → backend mengembalikan Err berbahasa Indonesia
        let mut r = JobRunner::new(None);
        let missing = std::env::temp_dir().join("pdfstudio_tidak_ada_f4.pdf");
        let direct = run_job(JobSpec::Compress {
            input: missing.clone(),
            out: std::env::temp_dir().join("o_f4.pdf"),
        })
        .unwrap_err();
        let id = match r.submit(JobRequest::from_spec(
            "Kompres",
            JobSpec::Compress {
                input: missing,
                out: std::env::temp_dir().join("o_f4.pdf"),
            },
        )) {
            SubmitOutcome::Accepted(id) => id,
            o => panic!("{o:?}"),
        };
        wait_until(&mut r, "gagal", |r| !r.is_busy());
        assert_eq!(r.get(id).unwrap().message.as_deref(), Some(direct.as_str()));
        assert_eq!(r.get(id).unwrap().state, JobState::Failed);
    }

    #[test]
    fn worker_panic_is_caught_and_worker_survives() {
        let exec: Executor = Arc::new(|s| {
            if format!("{s:?}").contains("boom") {
                panic!("meledak sengaja");
            }
            Ok("lanjut".to_string())
        });
        let mut r = JobRunner::with_executor(None, exec);
        let bad = match r.submit(JobRequest::from_spec("Panik", spec("boom.pdf"))) {
            SubmitOutcome::Accepted(id) => id,
            o => panic!("{o:?}"),
        };
        wait_until(&mut r, "panic selesai", |r| !r.is_busy());
        let j = r.get(bad).unwrap();
        assert_eq!(j.state, JobState::Failed);
        assert!(j.panicked);
        assert!(
            j.message.as_deref().unwrap().contains("meledak sengaja"),
            "{:?}",
            j.message
        );
        // pekerja masih hidup: job berikutnya berjalan normal
        let good = match r.submit(JobRequest::from_spec("Normal", spec("ok.pdf"))) {
            SubmitOutcome::Accepted(id) => id,
            o => panic!("{o:?}"),
        };
        wait_until(&mut r, "job setelah panic", |r| !r.is_busy());
        assert_eq!(r.get(good).unwrap().state, JobState::Success);
        assert_eq!(r.get(good).unwrap().message.as_deref(), Some("lanjut"));
    }

    #[test]
    fn task_closure_panic_and_success() {
        let mut r = JobRunner::with_executor(None, sleepy(1));
        let p = match r.submit(JobRequest::task("Task panik", "t:p", || {
            panic!("task meledak")
        })) {
            SubmitOutcome::Accepted(id) => id,
            o => panic!("{o:?}"),
        };
        wait_until(&mut r, "task panic", |r| !r.is_busy());
        assert!(r.get(p).unwrap().panicked);
        let ok = match r.submit(JobRequest::task("Task ok", "t:ok", || Ok("halo".into()))) {
            SubmitOutcome::Accepted(id) => id,
            o => panic!("{o:?}"),
        };
        wait_until(&mut r, "task ok", |r| !r.is_busy());
        assert_eq!(r.get(ok).unwrap().message.as_deref(), Some("halo"));
    }

    #[test]
    fn two_jobs_run_sequentially_never_concurrently_and_in_order() {
        let active = Arc::new(AtomicUsize::new(0));
        let max_active = Arc::new(AtomicUsize::new(0));
        let order = Arc::new(Mutex::new(Vec::<String>::new()));
        let (a, m, o) = (active.clone(), max_active.clone(), order.clone());
        let exec: Executor = Arc::new(move |s| {
            let now = a.fetch_add(1, Ordering::SeqCst) + 1;
            m.fetch_max(now, Ordering::SeqCst);
            o.lock().unwrap().push(format!("{s:?}"));
            std::thread::sleep(Duration::from_millis(120));
            a.fetch_sub(1, Ordering::SeqCst);
            Ok("selesai".into())
        });
        let mut r = JobRunner::with_executor(None, exec);
        let first = match r.submit(JobRequest::from_spec("Pertama", spec("1.pdf"))) {
            SubmitOutcome::Accepted(i) => i,
            o => panic!("{o:?}"),
        };
        let second = match r.submit(JobRequest::from_spec("Kedua", spec("2.pdf"))) {
            SubmitOutcome::Accepted(i) => i,
            o => panic!("{o:?}"),
        };
        assert_eq!(r.get(first).unwrap().state, JobState::Running);
        assert_eq!(
            r.get(second).unwrap().state,
            JobState::Queued,
            "job kedua harus antre"
        );
        assert_eq!((r.running_count(), r.queued_count()), (1, 1));
        wait_until(&mut r, "keduanya selesai", |r| !r.is_busy());
        assert_eq!(r.get(first).unwrap().state, JobState::Success);
        assert_eq!(r.get(second).unwrap().state, JobState::Success);
        assert_eq!(
            max_active.load(Ordering::SeqCst),
            1,
            "tidak boleh berjalan bersamaan"
        );
        let order = order.lock().unwrap();
        assert!(
            order[0].contains("1.pdf") && order[1].contains("2.pdf"),
            "{order:?}"
        );
        // job kedua mulai setelah yang pertama selesai
        assert!(r.get(second).unwrap().started.unwrap() >= r.get(first).unwrap().started.unwrap());
    }

    #[test]
    fn rapid_clicks_run_the_same_operation_only_once() {
        let calls = Arc::new(AtomicUsize::new(0));
        let c = calls.clone();
        let exec: Executor = Arc::new(move |_| {
            c.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(150));
            Ok("ok".into())
        });
        let mut r = JobRunner::with_executor(None, exec);
        let mut accepted = 0;
        let mut dup = 0;
        for _ in 0..25 {
            match r.submit(JobRequest::from_spec("Gabung", spec("same.pdf"))) {
                SubmitOutcome::Accepted(_) => accepted += 1,
                SubmitOutcome::Duplicate(_) => dup += 1,
                SubmitOutcome::QueueFull => panic!("tidak boleh penuh"),
            }
        }
        assert_eq!((accepted, dup), (1, 24));
        wait_until(&mut r, "selesai", |r| !r.is_busy());
        assert_eq!(
            calls.load(Ordering::SeqCst),
            1,
            "backend harus dipanggil tepat sekali"
        );
        // setelah selesai, operasi yang sama boleh dijalankan lagi
        assert!(matches!(
            r.submit(JobRequest::from_spec("Gabung", spec("same.pdf"))),
            SubmitOutcome::Accepted(_)
        ));
        wait_until(&mut r, "selesai lagi", |r| !r.is_busy());
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn different_operations_are_not_deduplicated_and_queue_is_bounded() {
        let mut r = JobRunner::with_executor(None, sleepy(400));
        assert!(matches!(
            r.submit(JobRequest::from_spec("0", spec("0.pdf"))),
            SubmitOutcome::Accepted(_)
        ));
        for i in 1..=MAX_QUEUE {
            assert!(
                matches!(
                    r.submit(JobRequest::from_spec("n", spec(&format!("{i}.pdf")))),
                    SubmitOutcome::Accepted(_)
                ),
                "i={i}"
            );
        }
        assert_eq!(r.queued_count(), MAX_QUEUE);
        assert_eq!(
            r.submit(JobRequest::from_spec("lebih", spec("lebih.pdf"))),
            SubmitOutcome::QueueFull
        );
    }

    #[test]
    fn queued_job_can_be_removed_but_running_job_cannot() {
        let ran = Arc::new(Mutex::new(Vec::<String>::new()));
        let r2 = ran.clone();
        let exec: Executor = Arc::new(move |s| {
            r2.lock().unwrap().push(format!("{s:?}"));
            std::thread::sleep(Duration::from_millis(150));
            Ok("ok".into())
        });
        let mut r = JobRunner::with_executor(None, exec);
        let run = match r.submit(JobRequest::from_spec("A", spec("a.pdf"))) {
            SubmitOutcome::Accepted(i) => i,
            o => panic!("{o:?}"),
        };
        let q = match r.submit(JobRequest::from_spec("B", spec("b.pdf"))) {
            SubmitOutcome::Accepted(i) => i,
            o => panic!("{o:?}"),
        };
        assert!(!r.remove_queued(run), "job berjalan tidak bisa dibatalkan");
        assert!(r.remove_queued(q));
        assert!(r.get(q).is_none());
        wait_until(&mut r, "selesai", |r| !r.is_busy());
        let ran = ran.lock().unwrap();
        assert_eq!(
            ran.len(),
            1,
            "job yang dihapus dari antrean tidak boleh berjalan: {ran:?}"
        );
        assert_eq!(r.get(run).unwrap().state, JobState::Success);
    }

    #[test]
    fn submit_and_poll_never_block_the_caller_while_job_is_slow() {
        let mut r = JobRunner::with_executor(None, sleepy(700));
        let t0 = Instant::now();
        r.submit(JobRequest::from_spec("Lambat", spec("slow.pdf")));
        let submit_time = t0.elapsed();
        let mut worst = Duration::ZERO;
        let loop_start = Instant::now();
        let mut polls = 0;
        while r.is_busy() && loop_start.elapsed() < Duration::from_secs(10) {
            let t = Instant::now();
            r.poll();
            worst = worst.max(t.elapsed());
            polls += 1;
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(
            submit_time < Duration::from_millis(50),
            "submit memblokir: {submit_time:?}"
        );
        assert!(
            worst < Duration::from_millis(50),
            "poll memblokir: {worst:?}"
        );
        assert!(
            polls > 20,
            "pemanggil harus bebas berputar saat job berjalan ({polls})"
        );
    }

    #[test]
    fn job_runs_on_a_different_thread_and_repaint_is_requested_on_completion() {
        let exec_thread = Arc::new(Mutex::new(None));
        let et = exec_thread.clone();
        let exec: Executor = Arc::new(move |_| {
            *et.lock().unwrap() = Some(std::thread::current().id());
            Ok("ok".into())
        });
        let ctx = Context::default();
        let repaints = Arc::new(AtomicUsize::new(0));
        let rp = repaints.clone();
        ctx.set_request_repaint_callback(move |_| {
            rp.fetch_add(1, Ordering::SeqCst);
        });
        let mut r = JobRunner::with_executor(Some(ctx), exec);
        r.submit(JobRequest::from_spec("T", spec("t.pdf")));
        wait_until(&mut r, "selesai", |r| !r.is_busy());
        assert_ne!(
            exec_thread.lock().unwrap().unwrap(),
            std::thread::current().id(),
            "harus di thread pekerja"
        );
        let t0 = Instant::now();
        while repaints.load(Ordering::SeqCst) == 0 && t0.elapsed() < Duration::from_secs(2) {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(
            repaints.load(Ordering::SeqCst) >= 1,
            "pekerja harus meminta repaint saat selesai"
        );
    }

    #[test]
    fn dismiss_and_finished_history_are_bounded() {
        let mut r = JobRunner::with_executor(None, sleepy(1));
        for i in 0..(MAX_FINISHED + 4) {
            r.submit(JobRequest::from_spec("x", spec(&format!("{i}.pdf"))));
            wait_until(&mut r, "selesai", |r| !r.is_busy());
        }
        assert_eq!(r.jobs().len(), MAX_FINISHED);
        let id = r.jobs()[0].id;
        r.dismiss(id);
        assert_eq!(r.jobs().len(), MAX_FINISHED - 1);
        r.dismiss_finished();
        assert!(r.jobs().is_empty());
        assert_eq!(r.overall(), JobState::Idle);
    }

    #[test]
    fn dismiss_does_not_remove_active_jobs() {
        let mut r = JobRunner::with_executor(None, sleepy(200));
        let id = match r.submit(JobRequest::from_spec("A", spec("a.pdf"))) {
            SubmitOutcome::Accepted(i) => i,
            o => panic!("{o:?}"),
        };
        r.dismiss(id);
        r.dismiss_finished();
        assert!(r.get(id).is_some());
        wait_until(&mut r, "selesai", |r| !r.is_busy());
    }

    #[test]
    fn summary_text_joins_first_two_lines_without_altering_original() {
        let m = "Berhasil: 120 halaman dikonversi ke JPG (200 DPI) di:
C:\\\\hasil\\\\heavy_out
Total ukuran: 80 MB";
        assert_eq!(
            summary_text(m),
            "Berhasil: 120 halaman dikonversi ke JPG (200 DPI) di: C:\\\\hasil\\\\heavy_out"
        );
        assert_eq!(summary_text("satu baris"), "satu baris");
        assert_eq!(summary_text(""), "");
    }

    #[test]
    fn first_line_helper() {
        assert_eq!(
            first_line("\n  Berhasil: 3 file\nlebih"),
            "Berhasil: 3 file"
        );
        assert_eq!(first_line(""), "");
    }
}
