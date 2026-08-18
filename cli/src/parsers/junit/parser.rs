use crate::parsers::gherkin::GherkinExtractor;
use crate::parsers::junit::models::{JunitRoot, JunitTestCase, JunitTestSuite};
use crate::test_models::{Test, TestStatus, TestSuite};
use crate::test_parser::TestParser;
use quick_xml::de::from_str;
use std::fs;
use std::path::Path;

pub struct JunitParser;

impl TestParser for JunitParser {
    fn parse(&self, file_path: &Path) -> Result<Vec<TestSuite>, String> {
        let suites = Self::deserialize_suites(file_path)?;
        Ok(Self::convert_to_test_suites(suites))
    }
}

impl JunitParser {
    fn deserialize_suites(file_path: &Path) -> Result<Vec<JunitTestSuite>, String> {
        let content = fs::read_to_string(file_path).map_err(|e| format!("I/O error: {}", e))?;
        let root: JunitRoot = from_str(&content).map_err(|e| e.to_string())?;

        match root {
            JunitRoot::TestSuites(suites) => Ok(suites.test_suites),
            JunitRoot::TestSuite(suite) => Ok(vec![suite]),
        }
    }

    fn convert_to_test_suites(suites: Vec<JunitTestSuite>) -> Vec<TestSuite> {
        suites
            .into_iter()
            .map(|junit_suite| {
                let suite_file = Self::resolve_suite_file(&junit_suite);
                let suite_name = GherkinExtractor::extract_feature_name(&junit_suite.name)
                    .unwrap_or(junit_suite.name);

                let tests = junit_suite
                    .test_cases
                    .into_iter()
                    .map(|case| Self::convert_to_test(case, &suite_name, suite_file.as_deref()))
                    .collect();

                TestSuite {
                    name: suite_name,
                    file: suite_file,
                    duration: junit_suite.time,
                    timestamp: junit_suite.timestamp,
                    tests,
                }
            })
            .collect()
    }

    fn resolve_suite_file(suite: &JunitTestSuite) -> Option<String> {
        if let Some(ref file) = suite.file {
            if let Some(feature_file) = GherkinExtractor::extract_file_path(file) {
                return Some(feature_file);
            }
            return Some(clean_file_path(file));
        }

        if let Some(feature_file) = GherkinExtractor::extract_file_path(&suite.name) {
            return Some(feature_file);
        }

        for case in &suite.test_cases {
            if let Some(ref file) = case.file {
                if let Some(feature_file) = GherkinExtractor::extract_file_path(file) {
                    return Some(feature_file);
                }
            }
            if let Some(feature_file) = GherkinExtractor::extract_file_path(&case.classname) {
                return Some(feature_file);
            }
        }

        None
    }

    fn convert_to_test(case: JunitTestCase, suite_name: &str, suite_file: Option<&str>) -> Test {
        let status = if let Some(failure) = case.failure {
            TestStatus::Failed(failure.message)
        } else if let Some(error) = case.error {
            TestStatus::Error(error.message)
        } else if let Some(skipped) = case.skipped {
            TestStatus::Skipped(skipped.message)
        } else {
            TestStatus::Passed
        };

        let console_output = build_console_output(case.system_out, case.system_err);

        let (name, ancestor_titles) = if GherkinExtractor::is_gherkin(
            suite_file,
            Some(&case.classname),
            Some(suite_name),
            Some(&case.name),
            console_output.as_deref(),
        ) {
            let metadata = GherkinExtractor::extract_metadata(
                suite_name,
                &case.classname,
                &case.name,
                &[],
                suite_file,
                case.file.as_deref(),
                console_output.as_deref(),
            );
            let mut ancestors = Vec::new();
            if let Some(rule) = metadata.rule_name {
                ancestors.push(rule);
            }
            (metadata.scenario_name, ancestors)
        } else {
            (case.name, Vec::new())
        };

        Test {
            name,
            time: case.time,
            status,
            ancestor_titles,
            console_output,
        }
    }
}

fn clean_file_path(path: &str) -> String {
    let cleaned = path.trim();
    let without_prefix = cleaned
        .strip_prefix("classpath:")
        .or_else(|| cleaned.strip_prefix("file:"))
        .unwrap_or(cleaned);
    without_prefix.replace('\\', "/")
}

fn build_console_output(system_out: Option<String>, system_err: Option<String>) -> Option<String> {
    let out = system_out.filter(|s| !s.trim().is_empty());
    let err = system_err.filter(|s| !s.trim().is_empty());
    match (out, err) {
        (Some(o), Some(e)) => Some(format!("{}\n{}", o, e)),
        (Some(o), None) => Some(o),
        (None, Some(e)) => Some(e),
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;
    use std::io::Write;
    use std::path::PathBuf;
    use tempfile::NamedTempFile;

    fn create_temp_xml_file(content: &str) -> NamedTempFile {
        let mut file = NamedTempFile::new().expect("Failed to create temp file");
        file.write_all(content.as_bytes())
            .expect("Failed to write to temp file");
        file
    }

    #[test]
    fn file_does_not_exist_expect_error() {
        let parser = JunitParser;
        let path = PathBuf::from("non_existent_file.xml");

        let result = parser.parse(&path);

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("I/O error:"));
    }

    #[parameterized(content = {
        r#"
            <testsuite>
            </testsuite>
        "#,
        r#"
            <testsuite />
        "#
    })]
    fn empty_test_suite_without_attributes(content: &str) {
        let file = create_temp_xml_file(content);

        let parser = JunitParser;
        let result = parser.parse(&file.path());

        assert!(result.is_ok());
        let tests = result.unwrap();
        assert_eq!(tests.len(), 1);
        let suite = &tests[0];
        assert_eq!(suite.name, "");
        assert_eq!(suite.duration, 0.0);
        assert_eq!(suite.timestamp, "");
        assert_eq!(suite.tests.len(), 0);
    }

    #[parameterized(content = {
        r#"
            <testsuites>
            </testsuites>
        "#,
        r#"
            <testsuites />
        "#
    })]
    fn empty_test_suites_without_attributes(content: &str) {
        let file = create_temp_xml_file(content);

        let parser = JunitParser;
        let result = parser.parse(&file.path());

        assert!(result.is_ok());
        let tests = result.unwrap();
        assert_eq!(tests.len(), 0);
    }

    #[test]
    fn test_suite_with_all_passed_tests() {
        // Arrange
        let xml_content = r#"
            <testsuite name="MyTestSuite" tests="2" failures="0" errors="0" skipped="0" time="0.123" timestamp="2023-10-27T10:00:00Z">
                <testcase name="test_success_1" classname="com.example.MyClass" time="0.05"></testcase>
                <testcase name="test_success_2" classname="com.example.MyClass" time="0.07"/>
            </testsuite>
        "#;
        let file = create_temp_xml_file(xml_content);

        // Act
        let parser = JunitParser;
        let result = parser.parse(&file.path());

        // Assert
        assert!(result.is_ok());
        let tests = result.unwrap();
        assert_eq!(tests.len(), 1);
        let suite = &tests[0];
        assert_eq!(suite.name, "MyTestSuite");
        assert_eq!(suite.duration, 0.123);
        assert_eq!(suite.timestamp, "2023-10-27T10:00:00Z");
        assert_eq!(suite.tests.len(), 2);

        assert_eq!(suite.tests[0].name, "test_success_1");
        assert_eq!(suite.tests[0].time, 0.05);
        assert_eq!(suite.tests[0].status, TestStatus::Passed);

        assert_eq!(suite.tests[1].name, "test_success_2");
        assert_eq!(suite.tests[1].time, 0.07);
        assert_eq!(suite.tests[1].status, TestStatus::Passed);
    }

    #[test]
    fn test_suites_with_multiple_suites() {
        // Arrange
        let xml_content = r#"
            <testsuites>
                <testsuite name="MyTestSuite1" tests="1" failures="0" errors="0" skipped="0" time="0.123" timestamp="2023-10-27T10:00:00Z">
                    <testcase name="test_success_1" classname="com.example.MyClass" time="0.05"></testcase>
                </testsuite>
                <testsuite name="MyTestSuite2" tests="1" failures="0" errors="0" skipped="0" time="0.123" timestamp="2023-10-27T10:00:00Z">
                    <testcase name="test_success_2" classname="com.example.MyClass" time="0.07"/>
                </testsuite>
            </testsuites>
        "#;
        let file = create_temp_xml_file(xml_content);

        // Act
        let parser = JunitParser;
        let result = parser.parse(&file.path());

        // Assert
        assert!(result.is_ok());
        let tests = result.unwrap();
        assert_eq!(tests.len(), 2);
        let suite1 = &tests[0];
        assert_eq!(suite1.name, "MyTestSuite1");
        assert_eq!(suite1.tests.len(), 1);
        let suite2 = &tests[1];
        assert_eq!(suite2.name, "MyTestSuite2");
        assert_eq!(suite2.tests.len(), 1);
    }

    #[test]
    fn test_suite_with_skipped_tests() {
        // Arrange
        let xml_content = r#"
            <testsuite name="MyTestSuite" tests="1" failures="0" errors="0" skipped="1" time="0.123" timestamp="2023-10-27T10:00:00Z">
                <testcase name="test" classname="com.example.MyClass" time="0.05">
                    <skipped message="Skipped test"/>
                </testcase>
            </testsuite>
        "#;
        let file = create_temp_xml_file(xml_content);

        // Act
        let parser = JunitParser;
        let result = parser.parse(&file.path());

        // Assert
        assert!(result.is_ok());
        let tests = result.unwrap();
        assert_eq!(tests.len(), 1);
        let suite = &tests[0];
        assert_eq!(suite.name, "MyTestSuite");
        assert_eq!(suite.duration, 0.123);
        assert_eq!(suite.timestamp, "2023-10-27T10:00:00Z");
        assert_eq!(suite.tests.len(), 1);

        assert_eq!(suite.tests[0].name, "test");
        assert_eq!(suite.tests[0].time, 0.05);
        assert_eq!(
            suite.tests[0].status,
            TestStatus::Skipped("Skipped test".to_string())
        );
    }

    #[test]
    fn test_suite_with_skipped_tests_without_message() {
        // Arrange
        let xml_content = r#"
            <testsuite name="MyTestSuite" tests="1" failures="0" errors="0" skipped="1" time="0.123" timestamp="2023-10-27T10:00:00Z">
                <testcase name="test" classname="com.example.MyClass" time="0.05">
                    <skipped/>
                </testcase>
            </testsuite>
        "#;
        let file = create_temp_xml_file(xml_content);

        // Act
        let parser = JunitParser;
        let result = parser.parse(&file.path());

        // Assert
        assert!(result.is_ok());
        let tests = result.unwrap();
        assert_eq!(tests.len(), 1);
        let suite = &tests[0];
        assert_eq!(suite.name, "MyTestSuite");
        assert_eq!(suite.duration, 0.123);
        assert_eq!(suite.timestamp, "2023-10-27T10:00:00Z");
        assert_eq!(suite.tests.len(), 1);

        assert_eq!(suite.tests[0].name, "test");
        assert_eq!(suite.tests[0].time, 0.05);
        assert_eq!(suite.tests[0].status, TestStatus::Skipped("".to_string()));
    }

    #[test]
    fn test_suite_with_failed_tests() {
        // Arrange
        let xml_content = r#"
            <testsuite name="MyTestSuite" tests="1" failures="1" errors="0" skipped="0" time="0.123" timestamp="2023-10-27T10:00:00Z">
                <testcase name="test" classname="com.example.MyClass" time="0.05">
                    <failure message="Failed test">
                        <error type="java.lang.AssertionError">
                            Assertion failed
                        </error>
                    </failure>
                </testcase>
            </testsuite>
        "#;
        let file = create_temp_xml_file(xml_content);

        // Act
        let parser = JunitParser;
        let result = parser.parse(&file.path());

        // Assert
        assert!(result.is_ok());
        let tests = result.unwrap();
        assert_eq!(tests.len(), 1);
        let suite = &tests[0];
        assert_eq!(suite.name, "MyTestSuite");
        assert_eq!(suite.duration, 0.123);
        assert_eq!(suite.timestamp, "2023-10-27T10:00:00Z");
        assert_eq!(suite.tests.len(), 1);

        assert_eq!(suite.tests[0].name, "test");
        assert_eq!(suite.tests[0].time, 0.05);
        assert_eq!(
            suite.tests[0].status,
            TestStatus::Failed("Failed test".to_string())
        )
    }

    #[test]
    fn test_suite_with_error_tests() {
        // Arrange
        let xml_content = r#"
            <testsuite name="MyTestSuite" tests="1" failures="0" errors="1" skipped="0" time="0.123" timestamp="2023-10-27T10:00:00Z" >
                <testcase name="test" classname="com.example.MyClass" time="0.05">
                    <error message="Error test">
                        <error type="java.lang.RuntimeException">
                            Runtime error
                        </error>
                    </error>
                </testcase>
            </testsuite>
        "#;
        let file = create_temp_xml_file(xml_content);

        // Act
        let parser = JunitParser;
        let result = parser.parse(&file.path());

        // Assert
        assert!(result.is_ok());
        let tests = result.unwrap();
        assert_eq!(tests.len(), 1);
        let suite = &tests[0];
        assert_eq!(suite.name, "MyTestSuite");
        assert_eq!(suite.duration, 0.123);
        assert_eq!(suite.timestamp, "2023-10-27T10:00:00Z");
        assert_eq!(suite.tests.len(), 1);

        assert_eq!(suite.tests[0].name, "test");
        assert_eq!(suite.tests[0].time, 0.05);
        assert_eq!(
            suite.tests[0].status,
            TestStatus::Error("Error test".to_string())
        );
    }

    #[test]
    fn test_suite_with_all_fields_and_all_types_of_tests() {
        // Arrange
        let xml_content = r#"
            <testsuite name="MyTestSuite" tests="3" failures="1" errors="1" skipped="1" time="1.234" timestamp="2024-10-27T10:00:00Z" assertions="20" file="tests/file">
                <testcase name="test_success" classname="com.example.MyClass" time="0.17" assertions="1" file="tests/file"/>
                <testcase name="test_failure" classname="com.example.MyClass" time="1.0">
                    <failure message="Failure message">
                        <error type="java.lang.AssertionError">
                            Assertion failed
                        </error>
                    </failure>
                </testcase>
                <testcase name="test_error" classname="com.example.MyClass" time="0.05">
                    <error message="Error message">
                        <error type="java.lang.RuntimeException">
                            Runtime error
                        </error>
                    </error>
                </testcase>
                <testcase name="test_skipped" classname="com.example.MyClass" time="0.02">
                    <skipped message="Skipped message"/>
                </testcase>
            </testsuite>
            "#;
        let file = create_temp_xml_file(xml_content);

        // Act
        let parser = JunitParser;
        let result = parser.parse(&file.path());

        // Assert
        assert!(result.is_ok());
        let tests = result.unwrap();
        assert_eq!(tests.len(), 1);
        let suite = &tests[0];
        assert_eq!(suite.name, "MyTestSuite");
        assert_eq!(suite.duration, 1.234);
        assert_eq!(suite.timestamp, "2024-10-27T10:00:00Z");
        assert_eq!(suite.tests.len(), 4);

        assert_eq!(suite.tests[0].name, "test_success");
        assert_eq!(suite.tests[0].time, 0.17);
        assert_eq!(suite.tests[0].status, TestStatus::Passed);

        assert_eq!(suite.tests[1].name, "test_failure");
        assert_eq!(suite.tests[1].time, 1.0);
        assert_eq!(
            suite.tests[1].status,
            TestStatus::Failed("Failure message".to_string())
        );

        assert_eq!(suite.tests[2].name, "test_error");
        assert_eq!(suite.tests[2].time, 0.05);
        assert_eq!(
            suite.tests[2].status,
            TestStatus::Error("Error message".to_string())
        );

        assert_eq!(suite.tests[3].name, "test_skipped");
        assert_eq!(suite.tests[3].time, 0.02);
        assert_eq!(
            suite.tests[3].status,
            TestStatus::Skipped("Skipped message".to_string())
        );
    }

    #[test]
    fn test_case_with_system_out_only_sets_console_output() {
        let xml_content = r#"
            <testsuite name="Suite" tests="1" failures="0" errors="0" skipped="0" time="0.1" timestamp="2024-01-01T00:00:00Z">
                <testcase name="test" classname="c" time="0.1">
                    <system-out><![CDATA[Hello stdout]]></system-out>
                </testcase>
            </testsuite>
        "#;
        let file = create_temp_xml_file(xml_content);
        let result = JunitParser.parse(file.path()).unwrap();
        assert_eq!(result[0].tests[0].console_output, Some("Hello stdout".to_string()));
    }

    #[test]
    fn test_case_with_system_err_only_sets_console_output() {
        let xml_content = r#"
            <testsuite name="Suite" tests="1" failures="0" errors="0" skipped="0" time="0.1" timestamp="2024-01-01T00:00:00Z">
                <testcase name="test" classname="c" time="0.1">
                    <system-err><![CDATA[Hello stderr]]></system-err>
                </testcase>
            </testsuite>
        "#;
        let file = create_temp_xml_file(xml_content);
        let result = JunitParser.parse(file.path()).unwrap();
        assert_eq!(result[0].tests[0].console_output, Some("Hello stderr".to_string()));
    }

    #[test]
    fn test_case_with_system_out_and_system_err_combines_both() {
        let xml_content = r#"
            <testsuite name="Suite" tests="1" failures="0" errors="0" skipped="0" time="0.1" timestamp="2024-01-01T00:00:00Z">
                <testcase name="test" classname="c" time="0.1">
                    <system-out><![CDATA[out line]]></system-out>
                    <system-err><![CDATA[err line]]></system-err>
                </testcase>
            </testsuite>
        "#;
        let file = create_temp_xml_file(xml_content);
        let result = JunitParser.parse(file.path()).unwrap();
        assert_eq!(result[0].tests[0].console_output, Some("out line\nerr line".to_string()));
    }

    #[test]
    fn test_case_without_system_out_or_err_has_no_console_output() {
        let xml_content = r#"
            <testsuite name="Suite" tests="1" failures="0" errors="0" skipped="0" time="0.1" timestamp="2024-01-01T00:00:00Z">
                <testcase name="test" classname="c" time="0.1"/>
            </testsuite>
        "#;
        let file = create_temp_xml_file(xml_content);
        let result = JunitParser.parse(file.path()).unwrap();
        assert_eq!(result[0].tests[0].console_output, None);
    }

    #[test]
    fn test_case_with_empty_system_out_and_err_has_no_console_output() {
        let xml_content = r#"
            <testsuite name="Suite" tests="1" failures="0" errors="0" skipped="0" time="0.1" timestamp="2024-01-01T00:00:00Z">
                <testcase name="test" classname="c" time="0.1">
                    <system-out><![CDATA[]]></system-out>
                    <system-err><![CDATA[]]></system-err>
                </testcase>
            </testsuite>
        "#;
        let file = create_temp_xml_file(xml_content);
        let result = JunitParser.parse(file.path()).unwrap();
        assert_eq!(result[0].tests[0].console_output, None);
    }

    #[test]
    fn test_suite_with_cucumber_classpath_feature_resolves_file_and_clean_scenario_name() {
        // Arrange
        let xml_content = r#"
            <testsuite name="Calculator" tests="2" failures="0" errors="0" skipped="0" time="0.085" timestamp="2025-01-06T15:34:21.123Z">
                <testcase name="Addition of two numbers" classname="classpath:features/calculator.feature" time="0.052">
                    <system-out><![CDATA[Scenario: Addition of two numbers
Given I have a calculator
When I add 5 and 7
Then the result should be 12]]></system-out>
                </testcase>
                <testcase name="Scenario: Subtraction of two numbers" classname="classpath:features/calculator.feature" time="0.021">
                    <system-out><![CDATA[Scenario: Subtraction of two numbers
Given I have a calculator
When I subtract 3 from 10
Then the result should be 7]]></system-out>
                </testcase>
            </testsuite>
        "#;
        let file = create_temp_xml_file(xml_content);

        // Act
        let result = JunitParser.parse(file.path()).unwrap();

        // Assert
        assert_eq!(result.len(), 1);
        let suite = &result[0];
        assert_eq!(suite.name, "Calculator");
        assert_eq!(suite.file, Some("features/calculator.feature".to_string()));
        assert_eq!(suite.tests.len(), 2);
        assert_eq!(suite.tests[0].name, "Addition of two numbers");
        assert_eq!(suite.tests[0].time, 0.052);
        assert_eq!(suite.tests[0].status, TestStatus::Passed);
        assert!(suite.tests[0].console_output.as_ref().unwrap().contains("Given I have a calculator"));

        assert_eq!(suite.tests[1].name, "Subtraction of two numbers");
        assert_eq!(suite.tests[1].time, 0.021);
    }

    #[test]
    fn test_suite_with_feature_in_suite_name_and_file_attribute() {
        // Arrange
        let xml_content = r#"
            <testsuite name="features/user_login.feature" file="src/test/resources/features/user_login.feature" tests="1" failures="1" errors="0" skipped="0" time="0.123" timestamp="2025-01-06T15:34:21.123Z">
                <testcase name="Failed login" classname="features/user_login.feature" time="0.123">
                    <failure message="Invalid credentials"/>
                </testcase>
            </testsuite>
        "#;
        let file = create_temp_xml_file(xml_content);

        // Act
        let result = JunitParser.parse(file.path()).unwrap();

        // Assert
        assert_eq!(result.len(), 1);
        let suite = &result[0];
        assert_eq!(suite.file, Some("src/test/resources/features/user_login.feature".to_string()));
        assert_eq!(suite.tests.len(), 1);
        assert_eq!(suite.tests[0].name, "Failed login");
        assert_eq!(suite.tests[0].status, TestStatus::Failed("Invalid credentials".to_string()));
    }
}
