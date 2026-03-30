use std::str::FromStr;

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use bitcoin::{
    absolute::LockTime,
    psbt::Psbt,
    transaction::Version,
    Amount, OutPoint, ScriptBuf, Sequence, Transaction, TxIn, TxOut, Witness,
};

use crate::types::{OutputEntry, Utxo};

fn hex_to_bytes(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0))
        .collect()
}

/// build psbt from selected inputs/outputs, returns base64
pub fn build_psbt(
    inputs: &[Utxo],
    outputs: &[OutputEntry],
    locktime_val: u32,
    sequence_val: u32,
) -> Result<String, String> {
    let lock_time = LockTime::from_consensus(locktime_val);

    let tx_inputs: Vec<TxIn> = inputs
        .iter()
        .map(|u| {
            let txid = bitcoin::Txid::from_str(&u.txid)
                .map_err(|e| format!("Invalid txid {}: {}", u.txid, e))
                .unwrap();
            TxIn {
                previous_output: OutPoint { txid, vout: u.vout },
                script_sig: ScriptBuf::new(),
                sequence: Sequence(sequence_val),
                witness: Witness::new(),
            }
        })
        .collect();

    let tx_outputs: Vec<TxOut> = outputs
        .iter()
        .map(|o| {
            let bytes = hex_to_bytes(&o.script_pubkey_hex);
            TxOut {
                value: Amount::from_sat(o.value_sats),
                script_pubkey: ScriptBuf::from_bytes(bytes),
            }
        })
        .collect();

    let tx = Transaction {
        version: Version::TWO,
        lock_time,
        input: tx_inputs,
        output: tx_outputs,
    };

    let mut psbt = Psbt::from_unsigned_tx(tx).map_err(|e| e.to_string())?;

    // signers need witness_utxo on each input
    for (i, utxo) in inputs.iter().enumerate() {
        let bytes = hex_to_bytes(&utxo.script_pubkey_hex);
        psbt.inputs[i].witness_utxo = Some(TxOut {
            value: Amount::from_sat(utxo.value_sats),
            script_pubkey: ScriptBuf::from_bytes(bytes),
        });
    }

    let serialized = psbt.serialize();
    Ok(BASE64.encode(&serialized))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::OutputEntry;

    fn test_utxo() -> Utxo {
        Utxo {
            txid: "1111111111111111111111111111111111111111111111111111111111111111".to_string(),
            vout: 0,
            value_sats: 100_000,
            script_pubkey_hex: "00141111111111111111111111111111111111111111".to_string(),
            script_type: "p2wpkh".to_string(),
            address: "bc1q...".to_string(),
        }
    }

    fn test_output(n: usize, value: u64) -> OutputEntry {
        OutputEntry {
            n,
            value_sats: value,
            script_pubkey_hex: "00142222222222222222222222222222222222222222".to_string(),
            script_type: "p2wpkh".to_string(),
            address: "bc1q...".to_string(),
            is_change: false,
        }
    }

    #[test]
    fn test_psbt_magic_bytes() {
        let inputs = vec![test_utxo()];
        let outputs = vec![test_output(0, 90_000)];
        let b64 = build_psbt(&inputs, &outputs, 0, 0xFFFF_FFFF).unwrap();
        let bytes = BASE64.decode(&b64).unwrap();
        assert_eq!(&bytes[..5], &[0x70, 0x73, 0x62, 0x74, 0xff]);
    }

    #[test]
    fn test_psbt_input_count() {
        let inputs = vec![test_utxo(), test_utxo()];
        let outputs = vec![test_output(0, 80_000)];
        let b64 = build_psbt(&inputs, &outputs, 0, 0xFFFF_FFFF).unwrap();
        let bytes = BASE64.decode(&b64).unwrap();
        let psbt = Psbt::deserialize(&bytes).unwrap();
        assert_eq!(psbt.inputs.len(), 2);
    }

    #[test]
    fn test_psbt_output_count() {
        let inputs = vec![test_utxo()];
        let outputs = vec![test_output(0, 70_000), test_output(1, 25_000)];
        let b64 = build_psbt(&inputs, &outputs, 0, 0xFFFF_FFFF).unwrap();
        let bytes = BASE64.decode(&b64).unwrap();
        let psbt = Psbt::deserialize(&bytes).unwrap();
        assert_eq!(psbt.unsigned_tx.output.len(), 2);
    }
}
