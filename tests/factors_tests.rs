use factors_kit::{FactorDay, FactorSeries, FactorsError, RateSeries, BP_SCALE};

#[test]
fn validates_and_windows() {
    let days: Vec<FactorDay> = (20260101..=20260110)
        .map(|d| FactorDay { date: d, mkt_rf: 9, smb: -23, hml: -28, rf: 1 })
        .collect();
    let fs = FactorSeries::new("ff-daily", days).expect("valid");
    assert_eq!(fs.start(), 20260101);
    let w = fs.window(20260103, 20260105);
    assert_eq!(w.days().len(), 3);
}

#[test]
fn rejects_duplicate_date() {
    let days = vec![
        FactorDay { date: 20260101, mkt_rf: 9, smb: -23, hml: -28, rf: 1 },
        FactorDay { date: 20260101, mkt_rf: 9, smb: -23, hml: -28, rf: 1 },
    ];
    assert!(matches!(
        FactorSeries::new("ff", days).unwrap_err(),
        FactorsError::DuplicateDate(20260101)
    ));
}

#[test]
fn alignment_carries_last_rate_forward() {
    // factors on 3 consecutive days; rates only on day 1 and day 3
    let days = vec![
        FactorDay { date: 20260101, mkt_rf: 9, smb: -23, hml: -28, rf: 1 },
        FactorDay { date: 20260102, mkt_rf: 5, smb: 1, hml: 2, rf: 1 },
        FactorDay { date: 20260103, mkt_rf: -3, smb: 0, hml: 4, rf: 2 },
    ];
    let fs = FactorSeries::new("ff", days).expect("valid");
    let rates = RateSeries::new(
        "DGS3MO",
        vec![(20260101, BP_SCALE / 100), (20260103, 2 * BP_SCALE / 100)],
    )
    .expect("valid");
    let rows = rates.aligned_rates(&fs);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].4, BP_SCALE / 100); // day 1: direct
    assert_eq!(rows[1].4, BP_SCALE / 100); // day 2: carried forward
    assert_eq!(rows[2].4, 2 * BP_SCALE / 100); // day 3: direct
}

#[test]
fn bp_scale_exact_for_two_decimals() {
    assert_eq!(factors_kit::pct_to_bp(0.09), 9);
    assert_eq!(factors_kit::pct_to_bp(4.31), 431);
    assert_eq!(factors_kit::pct_to_bp(17.01), 1701);
}
