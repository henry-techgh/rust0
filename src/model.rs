#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub file: String,//出错文件路径
    pub line: usize,//行号
    pub function: Option<String>,//所在函数名（可能没有）
    pub category: String,//问题类别
    pub severity: String,//严重级别
    pub message: String,//提示信息
    pub obligation: Option<String>,//对应形式化验证义务类型
}

//一个文件的扫描报告
#[derive(Debug, Clone)]
pub struct FileReport {
    pub file: String,
    pub diagnostics: Vec<Diagnostic>,
    pub passed: bool,//没有 severity == "error" 就为 true
    //此处待优化
}