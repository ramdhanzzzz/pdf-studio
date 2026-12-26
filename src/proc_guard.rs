// Penjaga proses anak Windows: semua proses turunan PDF Studio (Tesseract,
// LibreOffice, Argos, browser, Ghostscript) masuk ke satu Job Object dengan
// JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE. Saat proses induk keluar, handle job
// ditutup OS dan seluruh anak yang tersisa dihentikan, termasuk bila penutupan
// terjadi ketika job masih berjalan.
//
// Saat penutupan normal (`on_exit`), `terminate_children` menghentikan proses
// lain di job tanpa menghentikan proses PDF Studio sendiri, sehingga worker
// sempat keluar dan pembersihan staging/temp berjalan sebelum proses berakhir.
#[cfg(windows)]
mod imp {
    use std::sync::OnceLock;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectBasicProcessIdList,
        JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject,
        JOBOBJECT_BASIC_PROCESS_ID_LIST, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, TerminateProcess, PROCESS_TERMINATE,
    };

    struct Job(HANDLE);

    // HANDLE job hanya ditutup saat proses berakhir (atau saat drop).
    unsafe impl Send for Job {}
    unsafe impl Sync for Job {}

    impl Drop for Job {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }

    static JOB: OnceLock<Option<Job>> = OnceLock::new();

    fn job() -> Option<&'static Job> {
        JOB.get_or_init(|| unsafe {
            let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if handle.is_null() {
                return None;
            }
            let job = Job(handle);
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            if SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const core::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            ) == 0
            {
                return None;
            }
            if AssignProcessToJobObject(job.0, GetCurrentProcess()) == 0 {
                return None;
            }
            Some(job)
        })
        .as_ref()
    }

    pub fn install() {
        let _ = job();
    }

    /// Hentikan semua proses lain yang terdaftar di job (bukan PDF Studio).
    /// Mengembalikan jumlah proses yang berhasil dihentikan.
    pub fn terminate_children() -> usize {
        let Some(Some(job)) = JOB.get() else {
            return 0;
        };
        let me = std::process::id() as usize;
        let mut capacity = 64usize;
        let mut killed = 0usize;
        for _ in 0..8 {
            unsafe {
                // Layout: 2 x u32 (jumlah) lalu array usize PID. Vec<usize>
                // menyediakan alignment yang dibutuhkan struktur Windows.
                let mut buffer: Vec<usize> = vec![0; 1 + capacity];
                let bytes = (buffer.len() * std::mem::size_of::<usize>()) as u32;
                if QueryInformationJobObject(
                    job.0,
                    JobObjectBasicProcessIdList,
                    buffer.as_mut_ptr() as *mut core::ffi::c_void,
                    bytes,
                    std::ptr::null_mut(),
                ) == 0
                {
                    return killed;
                }
                let list = buffer.as_ptr() as *const JOBOBJECT_BASIC_PROCESS_ID_LIST;
                let total = (*list).NumberOfAssignedProcesses as usize;
                let count = (*list).NumberOfProcessIdsInList as usize;
                if total > capacity {
                    capacity = total + 8;
                    continue;
                }
                let pids_ptr = std::ptr::addr_of!((*list).ProcessIdList) as *const usize;
                let pids = std::slice::from_raw_parts(pids_ptr, count.min(capacity));
                for &pid in pids {
                    if pid == 0 || pid == me {
                        continue;
                    }
                    let handle = OpenProcess(PROCESS_TERMINATE, 0, pid as u32);
                    if !handle.is_null() {
                        if TerminateProcess(handle, 1) != 0 {
                            killed += 1;
                        }
                        CloseHandle(handle);
                    }
                }
                break;
            }
        }
        killed
    }
}

#[cfg(windows)]
pub use imp::{install, terminate_children};

#[cfg(not(windows))]
pub fn install() {}

#[cfg(not(windows))]
pub fn terminate_children() -> usize {
    0
}
