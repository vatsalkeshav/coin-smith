use crate::types::{Report, Warning};

/// check for anything abnormal and flag it
pub fn compute_warnings(report: &mut Report) {
    let mut warnings = Vec::new();

    // way too expensive
    if report.fee_sats > 1_000_000 || report.fee_rate_sat_vb > 200.0 {
        warnings.push(Warning { code: "HIGH_FEE".to_string() });
    }

    // tiny change output
    let has_dust_change = report
        .outputs
        .iter()
        .any(|o| o.is_change && o.value_sats < 546);
    if has_dust_change {
        warnings.push(Warning { code: "DUST_CHANGE".to_string() });
    }

    // no change back
    if report.change_index.is_none() {
        warnings.push(Warning { code: "SEND_ALL".to_string() });
    }

    // rbf is on
    if report.rbf_signaling {
        warnings.push(Warning { code: "RBF_SIGNALING".to_string() });
    }

    report.warnings = warnings;
}
