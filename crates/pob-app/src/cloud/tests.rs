use super::*;

const VERSION: &str = "^8v0.1.0";

#[test]
fn placeholder_attributes_are_cloud_failures() {
    for attribute in [FILE_ATTRIBUTE_OFFLINE, FILE_ATTRIBUTE_RECALL_ON_OPEN, FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS] {
        assert!(is_cloud_failure(Some(attribute | 0x20), Some(5)), "attribute {attribute:#x}");
    }
    // FILE_ATTRIBUTE_ARCHIVE | FILE_ATTRIBUTE_PINNED: a hydrated file.
    assert!(!is_cloud_failure(Some(0x20 | 0x8_0000), Some(5)));
    assert!(!is_cloud_failure(None, None));
}

#[test]
fn cloud_file_errors_are_cloud_failures() {
    // ERROR_CLOUD_FILE_PROVIDER_NOT_RUNNING, ERROR_CLOUD_FILE_NETWORK_UNAVAILABLE, ERROR_FILE_OFFLINE.
    for code in [362, 388, 4350] {
        assert!(is_cloud_failure(None, Some(code)), "error {code}");
    }
    // ERROR_FILE_NOT_FOUND, ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION, ERROR_NOT_A_CLOUD_FILE.
    for code in [2, 5, 32, 376] {
        assert!(!is_cloud_failure(Some(0x20), Some(code)), "error {code}");
    }
}

#[test]
fn ordinary_read_failures_keep_their_error() {
    let missing = std::env::temp_dir().join("pob-cloud-test-missing.xml");
    let error = read_to_string(&missing).unwrap_err();
    assert!(error.downcast_ref::<CloudReadError>().is_none());
    assert!(format!("{error:#}").contains("reading"), "{error:#}");
}

#[test]
fn files_outside_a_sync_root_have_no_provider() {
    assert_eq!(cloud_provider(&std::env::temp_dir()), None);
}

#[test]
fn popup_text_without_a_provider() {
    let popup = CloudErrorPopup::new(Some("C:/Builds/Cloud.xml"), None, VERSION);
    assert_eq!(
        popup.lines(),
        [
            "",
            "^7Cannot read file.",
            "",
            "Make sure your cloud provider is running then restart Path of Building (PoE2) and try again.",
            "",
            "^8'C:/Builds/Cloud.xml'",
            "status: nil",
            "",
            VERSION,
        ]
    );
}

#[test]
fn popup_text_names_the_provider_and_status() {
    let provider = CloudProvider { name: "OneDrive".into(), version: "25.1".into(), status: 4 };
    let popup = CloudErrorPopup::new(None, Some(&provider), VERSION);
    assert_eq!(popup.lines()[3], "Make sure OneDrive is running then restart Path of Building (PoE2) and try again.");
    assert_eq!(popup.lines()[4], "status: 4", "no file line without a file name");
}

#[test]
fn reports_are_taken_once() {
    let path = Path::new("cloud-report-test.xml");
    report(path);
    assert_eq!(take_reports_of(path), 1);
    assert_eq!(take_reports_of(path), 0);
}
