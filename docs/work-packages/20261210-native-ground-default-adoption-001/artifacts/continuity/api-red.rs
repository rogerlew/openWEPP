use openwepp_runner::RmePlantFreeJob;

pub fn require_checkpoint(job: &RmePlantFreeJob, bytes: &[u8], trusted: [u8; 32]) {
    let _ = job.execute_with_checkpoint();
    let _ = job.restore_checkpoint(bytes, trusted);
}
