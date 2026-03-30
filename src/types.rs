use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Utxo {
    pub txid: String,
    pub vout: u32,
    pub value_sats: u64,
    pub script_pubkey_hex: String,
    pub script_type: String,
    pub address: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Payment {
    pub address: String,
    pub script_pubkey_hex: String,
    pub script_type: String,
    pub value_sats: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeTemplate {
    pub address: String,
    pub script_pubkey_hex: String,
    pub script_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Policy {
    pub max_inputs: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fixture {
    pub network: String,
    pub utxos: Vec<Utxo>,
    pub payments: Vec<Payment>,
    pub change: ChangeTemplate,
    pub fee_rate_sat_vb: f64,
    pub rbf: Option<bool>,
    pub locktime: Option<u32>,
    pub current_height: Option<u32>,
    pub policy: Option<Policy>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputEntry {
    pub n: usize,
    pub value_sats: u64,
    pub script_pubkey_hex: String,
    pub script_type: String,
    pub address: String,
    pub is_change: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Warning {
    pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub ok: bool,
    pub network: String,
    pub strategy: String,
    pub selected_inputs: Vec<Utxo>,
    pub outputs: Vec<OutputEntry>,
    pub change_index: Option<usize>,
    pub fee_sats: u64,
    pub fee_rate_sat_vb: f64,
    pub vbytes: f64,
    pub rbf_signaling: bool,
    pub locktime: u32,
    pub locktime_type: String,
    pub psbt_base64: String,
    pub warnings: Vec<Warning>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy_comparison: Option<Vec<StrategyScore>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyScore {
    pub name: String,
    pub inputs: usize,
    pub fee_sats: u64,
    pub waste: u64,
    pub selected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorDetail {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorReport {
    pub ok: bool,
    pub error: ErrorDetail,
}

impl ErrorReport {
    pub fn new(code: &str, message: &str) -> Self {
        ErrorReport {
            ok: false,
            error: ErrorDetail {
                code: code.to_string(),
                message: message.to_string(),
            },
        }
    }
}
