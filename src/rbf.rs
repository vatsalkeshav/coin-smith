pub struct RbfResult {
    pub sequence: u32,
    pub locktime: u32,
    pub locktime_type: String,
    pub rbf_signaling: bool,
}

/// figure out nSequence and nLockTime from the rbf/locktime combo
pub fn compute_rbf_locktime(
    rbf: Option<bool>,
    locktime: Option<u32>,
    current_height: Option<u32>,
) -> RbfResult {
    let rbf_enabled = rbf.unwrap_or(false);

    let (sequence, lt) = match (rbf_enabled, locktime) {
        (false, None) => (0xFFFF_FFFF_u32, 0_u32),
        (false, Some(x)) => (0xFFFF_FFFE_u32, x),
        (true, Some(x)) => (0xFFFF_FFFD_u32, x),
        (true, None) => {
            let lt = current_height.unwrap_or(0);
            (0xFFFF_FFFD_u32, lt)
        }
    };

    RbfResult {
        sequence,
        locktime: lt,
        locktime_type: classify_locktime(lt).to_string(),
        rbf_signaling: rbf_enabled,
    }
}

/// block height vs unix timestamp vs none
pub fn classify_locktime(lt: u32) -> &'static str {
    if lt == 0 {
        "none"
    } else if lt < 500_000_000 {
        "block_height"
    } else {
        "unix_timestamp"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_rbf_no_locktime() {
        let r = compute_rbf_locktime(None, None, None);
        assert_eq!(r.sequence, 0xFFFF_FFFF);
        assert_eq!(r.locktime, 0);
        assert_eq!(r.locktime_type, "none");
        assert!(!r.rbf_signaling);
    }

    #[test]
    fn test_rbf_no_locktime_no_height() {
        let r = compute_rbf_locktime(Some(true), None, None);
        assert_eq!(r.sequence, 0xFFFF_FFFD);
        assert_eq!(r.locktime, 0);
        assert_eq!(r.locktime_type, "none");
        assert!(r.rbf_signaling);
    }

    #[test]
    fn test_rbf_anti_fee_sniping() {
        let r = compute_rbf_locktime(Some(true), None, Some(860_000));
        assert_eq!(r.sequence, 0xFFFF_FFFD);
        assert_eq!(r.locktime, 860_000);
        assert_eq!(r.locktime_type, "block_height");
        assert!(r.rbf_signaling);
    }

    #[test]
    fn test_locktime_boundary_block_height() {
        assert_eq!(classify_locktime(499_999_999), "block_height");
    }

    #[test]
    fn test_locktime_boundary_unix_timestamp() {
        assert_eq!(classify_locktime(500_000_000), "unix_timestamp");
    }
}
