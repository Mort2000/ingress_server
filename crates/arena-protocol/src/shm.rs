//! Shared naming contract for the server and SDK's POSIX SHM regions (D63)

use std::ffi::{CString, NulError};

/// Logical names for the public, ENL and RES partitions of one match
pub fn region_names(match_id: &str) -> (String, String, String) {
    (
        format!("/ingress-{match_id}-public"),
        format!("/ingress-{match_id}-enl"),
        format!("/ingress-{match_id}-res"),
    )
}

/// Convert a logical name to the name passed to shm_open and shm_unlink
pub fn object_name(name: &str) -> Result<CString, NulError> {
    let cname = CString::new(name)?;
    // Darwin's PSHMNAMLEN is 31 bytes. Hash the entire name, including
    // its partition suffix, so long match IDs keep three distinct regions
    #[cfg(target_os = "macos")]
    if name.len() > 31 {
        let digest = blake3::hash(name.as_bytes()).to_hex();
        return CString::new(format!("/ia{}", &digest[..28]));
    }
    Ok(cname)
}
