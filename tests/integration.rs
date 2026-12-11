use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("tempest_amber")
        .unwrap()
        .assert()
        .success();
}