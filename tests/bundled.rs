//! Renders a SQLite report with the library `load_bundled` finds. Needs REPORTING_REPO_ROOT.

use majorsilence_reporting::RdlLibrary;

#[test]
fn sqlite_report_has_rows() {
    let Ok(root) = std::env::var("REPORTING_REPO_ROOT") else {
        eprintln!("skipping: REPORTING_REPO_ROOT not set");
        return;
    };
    let lib = RdlLibrary::load_bundled().unwrap();
    let mut report = lib.report(format!("{root}/ReportTests/Reports/PushedDataCalculatedFieldTest.rdl"));
    report.set_connection_string(format!("Data Source={root}/Examples/northwindEF.db"));
    let csv = String::from_utf8(report.export_to_memory("csv").unwrap()).unwrap();
    assert!(csv.contains("ALFKI"), "the report has no data: {csv:?}");
}
