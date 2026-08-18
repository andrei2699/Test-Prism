#[derive(Debug, Clone, PartialEq, Default)]
pub struct GherkinMetadata {
    pub file: Option<String>,
    pub feature_name: Option<String>,
    pub rule_name: Option<String>,
    pub scenario_name: String,
    pub path: Vec<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GherkinStep {
    pub keyword: String,
    pub text: String,
    pub status: Option<String>,
    pub duration_ms: Option<u64>,
    pub data_table: Vec<Vec<String>>,
    pub doc_string: Option<String>,
    pub error_message: Option<String>,
}
