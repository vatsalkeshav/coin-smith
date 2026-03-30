use crate::types::{Fixture, Utxo, OutputEntry};
use crate::script::{ScriptType, estimate_vbytes};
use crate::selector::{greedy_select, SelectionError};

pub struct BuildResult {
    pub selected_inputs: Vec<Utxo>,
    pub outputs: Vec<OutputEntry>,
    pub change_index: Option<usize>,
    pub fee_sats: u64,
    pub vbytes: f64,
}

#[derive(Debug)]
pub enum BuildError {
    InsufficientFunds { available: u64, needed: u64 },
}

impl BuildError {
    pub fn to_error_report(&self) -> crate::types::ErrorReport {
        match self {
            BuildError::InsufficientFunds { available, needed } => {
                crate::types::ErrorReport::new(
                    "INSUFFICIENT_FUNDS",
                    &format!("Need {} sats, have {} available", needed, available),
                )
            }
        }
    }
}

fn from_selection_error(e: SelectionError) -> BuildError {
    match e {
        SelectionError::InsufficientFunds { available, needed } => {
            BuildError::InsufficientFunds { available, needed }
        }
    }
}

fn ceil_fee(vbytes: f64, rate: f64) -> u64 {
    (vbytes * rate).ceil() as u64
}

fn script_types_of(utxos: &[Utxo]) -> Vec<ScriptType> {
    utxos.iter().map(|u| ScriptType::from_str(&u.script_type)).collect()
}

/// two-pass coin selection: first without change, then with. if change is dust, just send all
pub fn build(fixture: &Fixture) -> Result<BuildResult, BuildError> {
    let payments_total: u64 = fixture.payments.iter().map(|p| p.value_sats).sum();
    let rate = fixture.fee_rate_sat_vb;
    let max_inputs = fixture.policy.as_ref().and_then(|p| p.max_inputs);

    let payment_types: Vec<ScriptType> = fixture
        .payments
        .iter()
        .map(|p| ScriptType::from_str(&p.script_type))
        .collect();

    let change_type = ScriptType::from_str(&fixture.change.script_type);

    // rough fee estimate to start with
    let first_type = fixture
        .utxos
        .first()
        .map(|u| ScriptType::from_str(&u.script_type))
        .unwrap_or(ScriptType::P2wpkh);

    let vbytes_init = estimate_vbytes(&[first_type], &payment_types);
    let fee_init = ceil_fee(vbytes_init, rate);

    let mut sel_a = greedy_select(&fixture.utxos, payments_total + fee_init, max_inputs)
        .map_err(from_selection_error)?;

    // keep re-selecting until fee stabilizes
    let (sel_a_types, vbytes_a);
    loop {
        let types = script_types_of(&sel_a.selected);
        let vb = estimate_vbytes(&types, &payment_types);
        let fee = ceil_fee(vb, rate);
        if sel_a.total_input_sats >= payments_total + fee {
            sel_a_types = types;
            vbytes_a = vb;
            break;
        }
        sel_a = greedy_select(&fixture.utxos, payments_total + fee, max_inputs)
            .map_err(from_selection_error)?;
    }

    // now try again with a change output
    let payment_and_change_types: Vec<ScriptType> = {
        let mut t = payment_types.clone();
        t.push(change_type.clone());
        t
    };

    let vbytes_b = estimate_vbytes(&sel_a_types, &payment_and_change_types);
    let fee_b = ceil_fee(vbytes_b, rate);

    // if this fails we just send all
    let sel_b_opt = greedy_select(&fixture.utxos, payments_total + fee_b, max_inputs).ok();

    let change_scenario = sel_b_opt.and_then(|sel_b| {
        let sel_b_types = script_types_of(&sel_b.selected);
        let vbytes_b2 = estimate_vbytes(&sel_b_types, &payment_and_change_types);
        let fee_b2 = ceil_fee(vbytes_b2, rate);
        let change_sats = sel_b.total_input_sats.saturating_sub(payments_total + fee_b2);
        if change_sats >= 546 {
            Some((sel_b, vbytes_b2, fee_b2, change_sats))
        } else {
            None
        }
    });

    if let Some((sel_b, vbytes_b2, fee_b2, change_sats)) = change_scenario {
        // got enough for change
        let mut outputs: Vec<OutputEntry> = fixture
            .payments
            .iter()
            .enumerate()
            .map(|(n, p)| OutputEntry {
                n,
                value_sats: p.value_sats,
                script_pubkey_hex: p.script_pubkey_hex.clone(),
                script_type: p.script_type.clone(),
                address: p.address.clone(),
                is_change: false,
            })
            .collect();

        let change_idx = outputs.len();
        outputs.push(OutputEntry {
            n: change_idx,
            value_sats: change_sats,
            script_pubkey_hex: fixture.change.script_pubkey_hex.clone(),
            script_type: fixture.change.script_type.clone(),
            address: fixture.change.address.clone(),
            is_change: true,
        });

        Ok(BuildResult {
            selected_inputs: sel_b.selected,
            outputs,
            change_index: Some(change_idx),
            fee_sats: fee_b2,
            vbytes: vbytes_b2,
        })
    } else {
        // no change, leftover goes to fee
        let outputs: Vec<OutputEntry> = fixture
            .payments
            .iter()
            .enumerate()
            .map(|(n, p)| OutputEntry {
                n,
                value_sats: p.value_sats,
                script_pubkey_hex: p.script_pubkey_hex.clone(),
                script_type: p.script_type.clone(),
                address: p.address.clone(),
                is_change: false,
            })
            .collect();

        // fee is just whatever's left
        let fee_actual = sel_a.total_input_sats.saturating_sub(payments_total);

        Ok(BuildResult {
            selected_inputs: sel_a.selected,
            outputs,
            change_index: None,
            fee_sats: fee_actual,
            vbytes: vbytes_a,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Payment, ChangeTemplate, Policy};

    fn make_fixture(
        utxo_values: &[(u64, &str)],
        payment_values: &[(u64, &str)],
        rate: f64,
        max_inputs: Option<usize>,
    ) -> Fixture {
        let utxos = utxo_values
            .iter()
            .enumerate()
            .map(|(i, (v, st))| crate::types::Utxo {
                txid: format!("{:064x}", i + 1),
                vout: 0,
                value_sats: *v,
                script_pubkey_hex: "00141111111111111111111111111111111111111111".to_string(),
                script_type: st.to_string(),
                address: "bc1q...".to_string(),
            })
            .collect();

        let payments = payment_values
            .iter()
            .map(|(v, st)| Payment {
                address: "bc1q...".to_string(),
                script_pubkey_hex: "00142222222222222222222222222222222222222222".to_string(),
                script_type: st.to_string(),
                value_sats: *v,
            })
            .collect();

        Fixture {
            network: "mainnet".to_string(),
            utxos,
            payments,
            change: ChangeTemplate {
                address: "bc1q...".to_string(),
                script_pubkey_hex: "00143333333333333333333333333333333333333333".to_string(),
                script_type: "p2wpkh".to_string(),
            },
            fee_rate_sat_vb: rate,
            rbf: None,
            locktime: None,
            current_height: None,
            policy: max_inputs.map(|m| Policy { max_inputs: Some(m) }),
        }
    }

    #[test]
    fn test_basic_change() {
        let f = make_fixture(&[(100_000, "p2wpkh")], &[(70_000, "p2wpkh")], 5.0, None);
        let r = build(&f).unwrap();
        assert!(r.change_index.is_some());
        assert_eq!(r.selected_inputs.len(), 1);
        let total_in: u64 = r.selected_inputs.iter().map(|u| u.value_sats).sum();
        let total_out: u64 = r.outputs.iter().map(|o| o.value_sats).sum();
        assert_eq!(total_in, total_out + r.fee_sats);
    }

    #[test]
    fn test_send_all_dust_change() {
        // change too small, should send all
        let f = make_fixture(&[(10_000, "p2wpkh")], &[(9_000, "p2wpkh")], 5.0, None);
        let r = build(&f).unwrap();
        assert!(r.change_index.is_none());
        let total_in: u64 = r.selected_inputs.iter().map(|u| u.value_sats).sum();
        let total_out: u64 = r.outputs.iter().map(|o| o.value_sats).sum();
        assert_eq!(total_in, total_out + r.fee_sats);
    }

    #[test]
    fn test_multi_input_required() {
        // needs both utxos
        let f = make_fixture(
            &[(15_000, "p2wpkh"), (12_000, "p2wpkh")],
            &[(20_000, "p2wpkh")],
            2.0,
            None,
        );
        let r = build(&f).unwrap();
        assert_eq!(r.selected_inputs.len(), 2);
        assert!(r.change_index.is_some());
        let total_in: u64 = r.selected_inputs.iter().map(|u| u.value_sats).sum();
        let total_out: u64 = r.outputs.iter().map(|o| o.value_sats).sum();
        assert_eq!(total_in, total_out + r.fee_sats);
    }

    #[test]
    fn test_fee_meets_target() {
        let f = make_fixture(&[(200_000, "p2wpkh")], &[(100_000, "p2wpkh")], 10.0, None);
        let r = build(&f).unwrap();
        // should at least cover the target rate
        let min_fee = (r.vbytes * 10.0).ceil() as u64;
        assert!(r.fee_sats >= min_fee);
    }

    #[test]
    fn test_insufficient_funds() {
        let f = make_fixture(&[(1_000, "p2wpkh")], &[(100_000, "p2wpkh")], 1.0, None);
        assert!(build(&f).is_err());
    }
}
