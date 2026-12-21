use sitterlight_research::summarize;

#[test]
fn worked_sample_keeps_precision_and_omits_unresolved_tail_ranks() {
    let summary = summarize(&[1., 1., 3., 5.]).unwrap();
    assert_eq!(summary.mean, 2.5);
    assert_eq!(summary.median, 2.);
    assert!((summary.variance - 11. / 3.).abs() < 1e-9);
    assert!(summary.ci95[0] < summary.mean && summary.ci95[1] > summary.mean);
    assert_eq!([summary.p95, summary.p99, summary.p999], [None; 3]);
    assert!(summarize(&[]).is_err());
}

#[test]
fn nearest_ranks_require_at_least_one_observation_in_the_tail() {
    let data: Vec<_> = (1..=1000).map(f64::from).collect();
    assert_eq!(summarize(&data[..20]).unwrap().p95, Some(19.));
    assert_eq!(summarize(&data[..99]).unwrap().p99, None);
    assert_eq!(summarize(&data[..100]).unwrap().p99, Some(99.));
    assert_eq!(summarize(&data).unwrap().p999, Some(999.));
    assert!(summarize(&[1., 0.]).is_err());
    assert!(summarize(&[1., f64::NAN]).is_err());
}
