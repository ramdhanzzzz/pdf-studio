# PowerShell script to add new tests for text extraction
$edit_rs = Get-Content "src/edit.rs" -Raw

# Add test module at the end of edit.rs (before the final }
# First, let's find where to insert

# Actually, let's just verify the current state and add tests properly
Write-Host "Checking test infrastructure..."