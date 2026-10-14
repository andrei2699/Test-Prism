use crate::parsers::gherkin::models::GherkinMetadata;

pub struct GherkinExtractor;

impl GherkinExtractor {
    pub fn is_gherkin(
        file: Option<&str>,
        classname: Option<&str>,
        suite_name: Option<&str>,
        test_name: Option<&str>,
        console_output: Option<&str>,
    ) -> bool {
        if file.map_or(false, Self::is_feature_path) {
            return true;
        }
        if classname.map_or(false, Self::is_feature_path) {
            return true;
        }
        if suite_name.map_or(false, Self::is_feature_path) {
            return true;
        }
        if classname.map_or(false, Self::is_cucumber_identifier) {
            return true;
        }
        if suite_name.map_or(false, Self::is_cucumber_identifier) {
            return true;
        }
        if test_name.map_or(false, Self::has_gherkin_keywords) {
            return true;
        }
        if suite_name.map_or(false, Self::has_gherkin_keywords) {
            return true;
        }
        if console_output.map_or(false, Self::has_gherkin_steps) {
            return true;
        }
        false
    }

    pub fn is_feature_path(path: &str) -> bool {
        path.contains(".feature")
    }

    pub fn is_cucumber_identifier(s: &str) -> bool {
        let lower = s.to_lowercase();
        lower.contains("cucumber") || lower.contains("gherkin")
    }

    pub fn extract_file_path(path_or_classname: &str) -> Option<String> {
        let cleaned = path_or_classname.trim();
        let without_prefix = cleaned
            .strip_prefix("classpath:")
            .or_else(|| cleaned.strip_prefix("file:"))
            .unwrap_or(cleaned);
        let normalized = without_prefix.replace('\\', "/");
        if let Some(idx) = normalized.find(".feature") {
            let file_part = &normalized[..idx + 8];
            return Some(file_part.trim_start_matches('/').to_string());
        }

        if Self::is_cucumber_identifier(&normalized) {
            let simple_name = normalized.split('.').last().unwrap_or(&normalized);
            let feature_name = if let Some(stripped) = simple_name.strip_suffix("Test") {
                if stripped.is_empty() {
                    "cucumber"
                } else {
                    stripped
                }
            } else {
                simple_name
            };
            return Some(format!("features/{}.feature", feature_name.to_lowercase()));
        }

        None
    }

    pub fn clean_scenario_name(name: &str) -> String {
        let words: Vec<&str> = name
            .split_whitespace()
            .filter(|w| !w.starts_with('@'))
            .collect();
        let without_tags = words.join(" ");
        let trimmed = without_tags.trim();
        let without_keyword = if let Some(stripped) = trimmed.strip_prefix("Scenario Outline:") {
            stripped.trim()
        } else if let Some(stripped) = trimmed.strip_prefix("Scenario:") {
            stripped.trim()
        } else if let Some(stripped) = trimmed.strip_prefix("Example:") {
            stripped.trim()
        } else {
            trimmed
        };
        without_keyword.to_string()
    }

    pub fn extract_tags(text: &str) -> Vec<String> {
        let mut tags = Vec::new();
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("Given")
                || trimmed.starts_with("When")
                || trimmed.starts_with("Then")
                || trimmed.starts_with("And")
                || trimmed.starts_with("But")
            {
                continue;
            }
            for token in trimmed.split_whitespace() {
                if token.starts_with('@') && token.len() > 1 {
                    let clean_tag = token.trim_matches(|c: char| !c.is_alphanumeric() && c != '_' && c != '-');
                    if !clean_tag.is_empty() {
                        let full_tag = format!("@{}", clean_tag);
                        if !tags.contains(&full_tag) {
                            tags.push(full_tag);
                        }
                    }
                }
            }
        }
        tags
    }

    pub fn extract_rule_name(text: &str) -> Option<String> {
        let trimmed = text.trim();
        if let Some(stripped) = trimmed.strip_prefix("Rule:") {
            Some(stripped.trim().to_string())
        } else if trimmed.starts_with("Rule ") {
            Some(trimmed[5..].trim().to_string())
        } else {
            None
        }
    }

    pub fn extract_feature_name(text: &str) -> Option<String> {
        let trimmed = text.trim();
        if let Some(stripped) = trimmed.strip_prefix("Feature:") {
            Some(stripped.trim().to_string())
        } else if trimmed.starts_with("Feature ") {
            Some(trimmed[8..].trim().to_string())
        } else {
            None
        }
    }

    pub fn extract_metadata(
        suite_name: &str,
        classname: &str,
        test_name: &str,
        ancestor_titles: &[String],
        suite_file: Option<&str>,
        case_file: Option<&str>,
        console_output: Option<&str>,
    ) -> GherkinMetadata {
        let file = case_file
            .and_then(Self::extract_file_path)
            .or_else(|| suite_file.and_then(Self::extract_file_path))
            .or_else(|| Self::extract_file_path(classname))
            .or_else(|| Self::extract_file_path(suite_name));

        let mut tags = Vec::new();
        tags.extend(Self::extract_tags(test_name));
        tags.extend(Self::extract_tags(suite_name));
        if let Some(output) = console_output {
            let output_header = output.lines().take(5).collect::<Vec<_>>().join("\n");
            for tag in Self::extract_tags(&output_header) {
                if !tags.contains(&tag) {
                    tags.push(tag);
                }
            }
        }

        let mut feature_name = Self::extract_feature_name(suite_name);
        let mut rule_name = Self::extract_rule_name(suite_name);

        for ancestor in ancestor_titles {
            if let Some(f) = Self::extract_feature_name(ancestor) {
                feature_name = Some(f);
            }
            if let Some(r) = Self::extract_rule_name(ancestor) {
                rule_name = Some(r);
            }
        }

        let scenario_name = Self::clean_scenario_name(test_name);

        let mut path = Vec::new();
        if let Some(ref f) = feature_name {
            path.push(f.clone());
        } else if !suite_name.is_empty() && !Self::is_feature_path(suite_name) {
            path.push(suite_name.to_string());
        }

        if let Some(ref r) = rule_name {
            if !path.contains(r) {
                path.push(r.clone());
            }
        }

        for ancestor in ancestor_titles {
            let cleaned_ancestor = if let Some(f) = Self::extract_feature_name(ancestor) {
                f
            } else if let Some(r) = Self::extract_rule_name(ancestor) {
                r
            } else {
                ancestor.clone()
            };
            if !path.contains(&cleaned_ancestor) {
                path.push(cleaned_ancestor);
            }
        }

        GherkinMetadata {
            file,
            feature_name,
            rule_name,
            scenario_name,
            path,
            tags,
        }
    }

    fn has_gherkin_keywords(text: &str) -> bool {
        let trimmed = text.trim();
        trimmed.starts_with("Scenario:")
            || trimmed.starts_with("Scenario Outline:")
            || trimmed.starts_with("Feature:")
            || trimmed.starts_with("Rule:")
            || trimmed.starts_with("Background:")
    }

    fn has_gherkin_steps(text: &str) -> bool {
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("Given ")
                || trimmed.starts_with("When ")
                || trimmed.starts_with("Then ")
                || trimmed.starts_with("Scenario: ")
                || trimmed.starts_with("Scenario Outline: ")
                || trimmed.starts_with("Feature: ")
                || trimmed.starts_with("Background: ")
                || trimmed.starts_with("Rule: ")
            {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_file_path_handles_classpath_and_file_prefixes() {
        assert_eq!(
            GherkinExtractor::extract_file_path("classpath:features/calculator.feature"),
            Some("features/calculator.feature".to_string())
        );
        assert_eq!(
            GherkinExtractor::extract_file_path("file:src/test/resources/features/calculator.feature:10"),
            Some("src/test/resources/features/calculator.feature".to_string())
        );
        assert_eq!(
            GherkinExtractor::extract_file_path("features\\user\\login.feature"),
            Some("features/user/login.feature".to_string())
        );
        assert_eq!(
            GherkinExtractor::extract_file_path("com.testprism.RegularTest"),
            None
        );
    }

    #[test]
    fn clean_scenario_name_removes_prefixes_and_tags() {
        assert_eq!(
            GherkinExtractor::clean_scenario_name("Scenario: Addition of two numbers"),
            "Addition of two numbers"
        );
        assert_eq!(
            GherkinExtractor::clean_scenario_name("Scenario Outline: Calculate sum with @smoke"),
            "Calculate sum with"
        );
        assert_eq!(
            GherkinExtractor::clean_scenario_name("Example: Valid user login"),
            "Valid user login"
        );
    }

    #[test]
    fn extract_tags_finds_all_unique_tags() {
        let text = "@smoke @regression\nScenario: Login\nGiven a user\n@wip";
        let tags = GherkinExtractor::extract_tags(text);
        assert_eq!(tags, vec!["@smoke", "@regression", "@wip"]);
    }

    #[test]
    fn extract_rule_and_feature_names() {
        assert_eq!(
            GherkinExtractor::extract_feature_name("Feature: User Authentication"),
            Some("User Authentication".to_string())
        );
        assert_eq!(
            GherkinExtractor::extract_rule_name("Rule: Password must be secure"),
            Some("Password must be secure".to_string())
        );
    }

    #[test]
    fn extract_metadata_creates_complete_gherkin_metadata() {
        // Arrange
        let suite_name = "Feature: Calculator";
        let classname = "classpath:features/calculator.feature";
        let test_name = "@smoke Scenario: Addition of two numbers";
        let ancestor_titles = vec!["Rule: Arithmetic operations".to_string()];
        let console_output = Some("@feature_tag\nBackground:\n  Given a calculator is initialized\nScenario: Addition\n  When I add 1 and 2\n  Then result is 3");

        // Act
        let metadata = GherkinExtractor::extract_metadata(
            suite_name,
            classname,
            test_name,
            &ancestor_titles,
            None,
            None,
            console_output,
        );

        // Assert
        assert_eq!(metadata.file, Some("features/calculator.feature".to_string()));
        assert_eq!(metadata.feature_name, Some("Calculator".to_string()));
        assert_eq!(metadata.rule_name, Some("Arithmetic operations".to_string()));
        assert_eq!(metadata.scenario_name, "Addition of two numbers");
        assert_eq!(metadata.path, vec!["Calculator", "Arithmetic operations"]);
        assert!(metadata.tags.contains(&"@smoke".to_string()));
        assert!(metadata.tags.contains(&"@feature_tag".to_string()));
    }
}
