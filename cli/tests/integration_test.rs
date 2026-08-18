use assert_json_diff::assert_json_eq;
use cli::commands::parse_command::parse_command;
use parameterized::parameterized;
use serde_json::Value;
use std::fs;
use tempfile::tempdir;

#[parameterized(input_file = {
    "tests/data/junit/input/folder",
    "tests/data/junit/input/TEST-com.testprism.DisplayNameTest.xml",
    "tests/data/junit/input/TEST-com.testprism.FailedTest.xml",
    "tests/data/junit/input/TEST-com.testprism.NestedTests$DeeperNestedTest$EvenDeeperNestedTest.xml",
    "tests/data/junit/input/TEST-com.testprism.NestedTests$InnerNestedTest.xml",
    "tests/data/junit/input/TEST-com.testprism.NestedTests.xml",
    "tests/data/junit/input/TEST-com.testprism.ParameterizedTests.xml",
    "tests/data/junit/input/TEST-com.testprism.SkippedTest.xml",
    "tests/data/junit/input/TEST-com.testprism.SuccessTest.xml",
    "tests/data/junit/input/TEST-com.testprism.TestWithMultipleTypes.xml",
    "tests/data/junit/input/TEST-com.testprism.WithConsoleOutput.xml",
    "tests/data/junit/input/TEST-com.testprism.CucumberTest.xml",
}, expected_output_file = {
    "tests/data/junit/output/folder.json",
    "tests/data/junit/output/TEST-com.testprism.DisplayNameTest.json",
    "tests/data/junit/output/TEST-com.testprism.FailedTest.json",
    "tests/data/junit/output/TEST-com.testprism.NestedTests$DeeperNestedTest$EvenDeeperNestedTest.json",
    "tests/data/junit/output/TEST-com.testprism.NestedTests$InnerNestedTest.json",
    "tests/data/junit/output/TEST-com.testprism.NestedTests.json",
    "tests/data/junit/output/TEST-com.testprism.ParameterizedTests.json",
    "tests/data/junit/output/TEST-com.testprism.SkippedTest.json",
    "tests/data/junit/output/TEST-com.testprism.SuccessTest.json",
    "tests/data/junit/output/TEST-com.testprism.TestWithMultipleTypes.json",
    "tests/data/junit/output/TEST-com.testprism.WithConsoleOutput.json",
    "tests/data/junit/output/TEST-com.testprism.CucumberTest.json",
})]
fn junit_parse_command(input_file: &str, expected_output_file: &str) {
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.json");
    let output_path_str = output_path.to_str().unwrap().to_string();

    parse_command(
        "junit".to_string(),
        input_file.to_string(),
        output_path_str.to_string(),
        "2025-01-06T15:34:21.123Z".to_string(),
        vec![],
        None,
    );

    let actual_content = fs::read_to_string(output_path).expect("Failed to read output file");
    let expected_content =
        fs::read_to_string(expected_output_file).expect("Failed to read expected output file");

    let actual_json: Value =
        serde_json::from_str(&actual_content).expect("Failed to parse actual JSON");
    let expected_json: Value =
        serde_json::from_str(&expected_content).expect("Failed to parse expected JSON");
    assert_json_eq!(actual_json, expected_json);
}

#[parameterized(input_file = {
    "tests/data/vitest/input/vitest-report.json",
}, expected_output_file = {
    "tests/data/vitest/output/vitest-report.json",
})]
fn vitest_parse_command(input_file: &str, expected_output_file: &str) {
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.json");
    let output_path_str = output_path.to_str().unwrap().to_string();

    parse_command(
        "vitest".to_string(),
        input_file.to_string(),
        output_path_str.to_string(),
        "2025-01-06T15:34:21.123Z".to_string(),
        vec![],
        None,
    );

    let actual_content = fs::read_to_string(output_path).expect("Failed to read output file");
    let expected_content =
        fs::read_to_string(expected_output_file).expect("Failed to read expected output file");
    let actual_json: Value =
        serde_json::from_str(&actual_content).expect("Failed to parse actual JSON");
    let expected_json: Value =
        serde_json::from_str(&expected_content).expect("Failed to parse expected JSON");
    assert_json_eq!(actual_json, expected_json);
}

#[parameterized(input_file = {
    "tests/data/jest/input/jest-report.json",
}, expected_output_file = {
    "tests/data/jest/output/jest-report.json",
})]
fn jest_parse_command(input_file: &str, expected_output_file: &str) {
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.json");
    let output_path_str = output_path.to_str().unwrap().to_string();

    parse_command(
        "jest".to_string(),
        input_file.to_string(),
        output_path_str.to_string(),
        "2025-01-06T15:34:21.123Z".to_string(),
        vec![],
        None,
    );

    let actual_content = fs::read_to_string(output_path).expect("Failed to read output file");
    let expected_content =
        fs::read_to_string(expected_output_file).expect("Failed to read expected output file");
    let actual_json: Value =
        serde_json::from_str(&actual_content).expect("Failed to parse actual JSON");
    let expected_json: Value =
        serde_json::from_str(&expected_content).expect("Failed to parse expected JSON");
    assert_json_eq!(actual_json, expected_json);
}

#[parameterized(input_file = {
    "tests/data/generic/input/generic-report.json",
}, expected_output_file = {
    "tests/data/generic/output/generic-report.json",
})]
fn generic_parse_command(input_file: &str, expected_output_file: &str) {
    let temp_dir = tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.json");
    let output_path_str = output_path.to_str().unwrap().to_string();

    parse_command(
        "json".to_string(),
        input_file.to_string(),
        output_path_str.to_string(),
        "2025-01-06T15:34:21.123Z".to_string(),
        vec![],
        Some("tests/data/generic/input/mapping.json".to_string()),
    );

    let actual_content = fs::read_to_string(output_path).expect("Failed to read output file");
    let expected_content =
        fs::read_to_string(expected_output_file).expect("Failed to read expected output file");
    let actual_json: Value =
        serde_json::from_str(&actual_content).expect("Failed to parse actual JSON");
    let expected_json: Value =
        serde_json::from_str(&expected_content).expect("Failed to parse expected JSON");
    assert_json_eq!(actual_json, expected_json);
}
