pub const TX_OVERHEAD_VBYTES: f64 = 10.5;

#[derive(Debug, Clone, PartialEq)]
pub enum ScriptType {
    P2wpkh,
    P2pkh,
    P2shP2wpkh,
    P2tr,
    Unknown,
}

impl ScriptType {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "p2wpkh" => Self::P2wpkh,
            "p2pkh" => Self::P2pkh,
            "p2sh-p2wpkh" | "p2sh_p2wpkh" => Self::P2shP2wpkh,
            "p2tr" => Self::P2tr,
            _ => Self::Unknown,
        }
    }

    #[allow(dead_code)]
    pub fn from_script_hex(hex: &str) -> Self {
        if hex.starts_with("0014") && hex.len() == 44 {
            Self::P2wpkh
        } else if hex.starts_with("5120") && hex.len() == 68 {
            Self::P2tr
        } else if hex.starts_with("76a914") && hex.ends_with("88ac") {
            Self::P2pkh
        } else if hex.starts_with("a914") && hex.ends_with("87") {
            Self::P2shP2wpkh
        } else {
            Self::Unknown
        }
    }

    pub fn input_vbytes(&self) -> f64 {
        match self {
            Self::P2wpkh => 68.0,
            Self::P2pkh => 148.0,
            Self::P2shP2wpkh => 91.0,
            Self::P2tr => 58.0,
            Self::Unknown => 148.0,
        }
    }

    pub fn output_vbytes(&self) -> f64 {
        match self {
            Self::P2wpkh => 31.0,
            Self::P2pkh => 34.0,
            Self::P2shP2wpkh => 32.0,
            Self::P2tr => 43.0,
            Self::Unknown => 34.0,
        }
    }
}

pub fn estimate_vbytes(inputs: &[ScriptType], outputs: &[ScriptType]) -> f64 {
    let input_sum: f64 = inputs.iter().map(|i| i.input_vbytes()).sum();
    let output_sum: f64 = outputs.iter().map(|o| o.output_vbytes()).sum();
    TX_OVERHEAD_VBYTES + input_sum + output_sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_script_type_from_str() {
        assert_eq!(ScriptType::from_str("p2wpkh"), ScriptType::P2wpkh);
        assert_eq!(ScriptType::from_str("p2pkh"), ScriptType::P2pkh);
        assert_eq!(ScriptType::from_str("p2sh-p2wpkh"), ScriptType::P2shP2wpkh);
        assert_eq!(ScriptType::from_str("p2tr"), ScriptType::P2tr);
        assert_eq!(ScriptType::from_str("unknown"), ScriptType::Unknown);
    }

    #[test]
    fn test_estimate_vbytes() {
        let inputs = vec![ScriptType::P2wpkh];
        let outputs = vec![ScriptType::P2wpkh, ScriptType::P2wpkh];
        // 10.5 + 68 + 31 + 31
        assert_eq!(estimate_vbytes(&inputs, &outputs), 140.5);
    }
}
