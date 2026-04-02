use crate::gido_paths;
use crate::lex::types::LexContract;
use std::fs;

pub fn parse_contract(input: &str) -> Result<LexContract, toml::de::Error> {
    toml::from_str(input)
}

pub fn serialize_contract(contract: &LexContract) -> Result<String, toml::ser::Error> {
    toml::to_string(contract)
}

pub fn write_contract(contract: &LexContract) -> Result<(), String> {
    let serialized = serialize_contract(contract)
        .map_err(|e| format!("계약 직렬화 실패: {}", e))?;
    write_serialized_contract(&contract.meta.spec_id, &serialized)
}

pub fn write_serialized_contract(spec_id: &str, serialized: &str) -> Result<(), String> {
    if std::env::var("GIDO_LEX_WRITE_FAIL").ok().as_deref() == Some("1") {
        return Err("injected lex contract write failure".to_string());
    }

    let path = gido_paths::contract_file(spec_id);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("계약 디렉토리 생성 실패: {}", e))?;
    }

    let temp_path = temp_contract_path(&path);
    fs::write(&temp_path, serialized).map_err(|e| format!("계약 임시 파일 쓰기 실패: {}", e))?;
    fs::rename(&temp_path, &path).map_err(|e| {
        let _ = fs::remove_file(&temp_path);
        format!("계약 파일 반영 실패: {}", e)
    })
}

fn temp_contract_path(path: &std::path::Path) -> std::path::PathBuf {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("contract.toml");
    path.with_file_name(format!("{}.tmp", file_name))
}
