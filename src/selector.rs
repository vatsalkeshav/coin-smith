use crate::types::Utxo;

pub struct SelectionResult {
    pub selected: Vec<Utxo>,
    pub total_input_sats: u64,
}

#[derive(Debug)]
pub enum SelectionError {
    InsufficientFunds { available: u64, needed: u64 },
}

/// pick smallest coins 1st
pub fn smallest_first_select(
    utxos: &[Utxo],
    target_sats: u64,
    max_inputs: Option<usize>,
) -> Result<SelectionResult, SelectionError> {
    let mut sorted: Vec<&Utxo> = utxos.iter().collect();
    sorted.sort_by_key(|u| u.value_sats);
    select_from(&sorted, target_sats, max_inputs)
}

/// pick biggest coins 1st, respects max_inputs
pub fn greedy_select(
    utxos: &[Utxo],
    target_sats: u64,
    max_inputs: Option<usize>,
) -> Result<SelectionResult, SelectionError> {
    let mut sorted: Vec<&Utxo> = utxos.iter().collect();
    sorted.sort_by(|a, b| b.value_sats.cmp(&a.value_sats));
    select_from(&sorted, target_sats, max_inputs)
}

fn select_from(
    sorted: &[&Utxo],
    target_sats: u64,
    max_inputs: Option<usize>,
) -> Result<SelectionResult, SelectionError> {
    let cap = max_inputs.unwrap_or(usize::MAX);
    let mut selected = Vec::new();
    let mut total = 0u64;

    for utxo in sorted.iter().take(cap) {
        selected.push((*utxo).clone());
        total = total.saturating_add(utxo.value_sats);
        if total >= target_sats {
            break;
        }
    }

    if total < target_sats {
        let available: u64 = sorted.iter().map(|u| u.value_sats).sum();
        return Err(SelectionError::InsufficientFunds {
            available,
            needed: target_sats,
        });
    }

    Ok(SelectionResult {
        selected,
        total_input_sats: total,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_utxo(txid: &str, value: u64) -> Utxo {
        Utxo {
            txid: txid.to_string(),
            vout: 0,
            value_sats: value,
            script_pubkey_hex: "00141111111111111111111111111111111111111111".to_string(),
            script_type: "p2wpkh".to_string(),
            address: "bc1q...".to_string(),
        }
    }

    #[test]
    fn test_sufficient_single() {
        let utxos = vec![make_utxo("aa", 10000), make_utxo("bb", 5000)];
        let r = greedy_select(&utxos, 7000, None).unwrap();
        assert_eq!(r.selected.len(), 1);
        assert_eq!(r.total_input_sats, 10000);
    }

    #[test]
    fn test_multi_input_needed() {
        let utxos = vec![
            make_utxo("aa", 1000),
            make_utxo("bb", 1000),
            make_utxo("cc", 1000),
        ];
        let r = greedy_select(&utxos, 2500, None).unwrap();
        assert_eq!(r.selected.len(), 3);
        assert_eq!(r.total_input_sats, 3000);
    }

    #[test]
    fn test_insufficient_funds() {
        let utxos = vec![make_utxo("aa", 100)];
        let err = greedy_select(&utxos, 200, None);
        assert!(matches!(err, Err(SelectionError::InsufficientFunds { .. })));
    }

    #[test]
    fn test_max_inputs_respected() {
        let utxos = vec![
            make_utxo("aa", 10000),
            make_utxo("bb", 5000),
            make_utxo("cc", 3000),
        ];
        // only 1 input allowed, biggest coin wins
        let r = greedy_select(&utxos, 7000, Some(1)).unwrap();
        assert_eq!(r.selected.len(), 1);
        assert_eq!(r.total_input_sats, 10000);
    }

    #[test]
    fn test_sort_order_descending() {
        let utxos = vec![
            make_utxo("aa", 5000),
            make_utxo("bb", 10000),
            make_utxo("cc", 3000),
        ];
        // should grab biggest 1st
        let r = greedy_select(&utxos, 12000, None).unwrap();
        assert_eq!(r.selected[0].value_sats, 10000);
        assert_eq!(r.selected[1].value_sats, 5000);
        assert_eq!(r.total_input_sats, 15000);
    }
}
