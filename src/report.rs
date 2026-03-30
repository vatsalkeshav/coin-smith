use crate::script::{ScriptType, estimate_vbytes};
use crate::selector::smallest_first_select;
use crate::types::{ErrorReport, Fixture, Report, StrategyScore};
use crate::{engine, psbt, rbf, warnings};

/// main entry pt: fixture in, report json out
pub fn build_report(fixture: &Fixture) -> Result<String, ErrorReport> {
    // rbf + locktime
    let rbf_result =
        rbf::compute_rbf_locktime(fixture.rbf, fixture.locktime, fixture.current_height);

    // coin selection + fees
    let build = engine::build(fixture).map_err(|e| e.to_error_report())?;

    // psbt
    let psbt_b64 = psbt::build_psbt(
        &build.selected_inputs,
        &build.outputs,
        rbf_result.locktime,
        rbf_result.sequence,
    )
    .map_err(|e| ErrorReport::new("PSBT_ERROR", &e))?;

    // actual fee rate
    let fee_rate_actual = if build.vbytes > 0.0 {
        build.fee_sats as f64 / build.vbytes
    } else {
        0.0
    };

    let strategy = if build.change_index.is_none() {
        "send_all".to_string()
    } else {
        "greedy".to_string()
    };

    // compare with alt strategy
    let strategy_comparison = compare_strategies(fixture, &build);

    // put it all together
    let mut report = Report {
        ok: true,
        network: fixture.network.clone(),
        strategy,
        selected_inputs: build.selected_inputs,
        outputs: build.outputs,
        change_index: build.change_index,
        fee_sats: build.fee_sats,
        fee_rate_sat_vb: fee_rate_actual,
        vbytes: build.vbytes,
        rbf_signaling: rbf_result.rbf_signaling,
        locktime: rbf_result.locktime,
        locktime_type: rbf_result.locktime_type,
        psbt_base64: psbt_b64,
        warnings: Vec::new(),
        strategy_comparison,
    };

    // warnings
    warnings::compute_warnings(&mut report);

    serde_json::to_string_pretty(&report)
        .map_err(|e| ErrorReport::new("SERIALIZATION_ERROR", &e.to_string()))
}

/// see how smallest-first would've done
fn compare_strategies(
    fixture: &Fixture,
    chosen: &engine::BuildResult,
) -> Option<Vec<StrategyScore>> {
    let payments_total: u64 = fixture.payments.iter().map(|p| p.value_sats).sum();
    let max_inputs = fixture.policy.as_ref().and_then(|p| p.max_inputs);
    let payment_types: Vec<ScriptType> = fixture
        .payments
        .iter()
        .map(|p| ScriptType::from_str(&p.script_type))
        .collect();

    let target = payments_total + chosen.fee_sats;
    let alt = smallest_first_select(&fixture.utxos, target, max_inputs).ok()?;

    let alt_types: Vec<ScriptType> = alt
        .selected
        .iter()
        .map(|u| ScriptType::from_str(&u.script_type))
        .collect();
    let alt_vbytes = estimate_vbytes(&alt_types, &payment_types);
    let alt_fee = (alt_vbytes * fixture.fee_rate_sat_vb).ceil() as u64;
    let alt_waste = alt.total_input_sats.saturating_sub(payments_total + alt_fee);

    let chosen_waste = chosen
        .selected_inputs
        .iter()
        .map(|u| u.value_sats)
        .sum::<u64>()
        .saturating_sub(payments_total + chosen.fee_sats);

    Some(vec![
        StrategyScore {
            name: "greedy (largest-first)".into(),
            inputs: chosen.selected_inputs.len(),
            fee_sats: chosen.fee_sats,
            waste: chosen_waste,
            selected: true,
        },
        StrategyScore {
            name: "smallest-first".into(),
            inputs: alt.selected.len(),
            fee_sats: alt_fee,
            waste: alt_waste,
            selected: false,
        },
    ])
}
