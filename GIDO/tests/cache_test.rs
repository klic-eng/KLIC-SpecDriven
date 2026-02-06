//! Cache System Integration Tests
//!
//! 캐시 시스템 통합 테스트

#[test]
fn test_web_command_exists() {
    // 웹 명령어가 존재하는지 확인 (tools web로 이동)
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("gido");
    cmd.args(["tools", "web", "--help"]);
    cmd.assert().success();
}

#[test]
fn test_quality_command_exists() {
    // 품질 명령어가 존재하는지 확인 (새로운 계층형 명령어)
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("gido");
    cmd.args(["check", "--help"]);
    cmd.assert().success();
}

#[test]
fn test_report_command_exists() {
    // 리포트 명령어가 존재하는지 확인 (check quality report)
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("gido");
    cmd.args(["check", "quality", "--help"]);
    cmd.assert().success();
}
