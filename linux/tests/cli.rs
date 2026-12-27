use std::{
    net::UdpSocket,
    process::{Command, Stdio},
    thread,
    time::Duration,
};

#[test]
fn session_returns_the_game_exit_status() {
    let status = Command::new(env!("CARGO_BIN_EXE_ball-horizon"))
        .args(["session", "/bin/sh", "-c", "exit 7"])
        .env("DISPLAY", ":99999")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("session should run");

    assert_eq!(status.code(), Some(7));
}

#[test]
fn probe_rejects_a_non_fh6_datagram() {
    let port = UdpSocket::bind(("127.0.0.1", 0))
        .expect("temporary UDP socket")
        .local_addr()
        .unwrap()
        .port();
    let mut probe = Command::new(env!("CARGO_BIN_EXE_ball-horizon"))
        .args(["probe", &port.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("probe should start");

    thread::sleep(Duration::from_millis(100));
    UdpSocket::bind(("127.0.0.1", 0))
        .unwrap()
        .send_to(&[0_u8; 12], ("127.0.0.1", port))
        .expect("send test datagram");

    assert!(!probe.wait().unwrap().success());
}

#[test]
fn overlay_refuses_to_start_over_a_corrupt_state_file() {
    let truncated = br#"{"vehicles":{"42":"#;
    let state_home =
        std::env::temp_dir().join(format!("ball-horizon-corrupt-state-{}", std::process::id()));
    let path = state_home.join("ball-horizon/vehicles.json");
    std::fs::create_dir_all(path.parent().unwrap()).expect("create state directory");
    std::fs::write(&path, truncated).expect("write truncated state");

    let output = Command::new(env!("CARGO_BIN_EXE_ball-horizon"))
        .arg("overlay")
        .env("XDG_STATE_HOME", &state_home)
        .env("DISPLAY", ":99999")
        .env_remove("WAYLAND_DISPLAY")
        .output()
        .expect("overlay should run");
    let kept = std::fs::read(&path).expect("read state file");
    std::fs::remove_dir_all(state_home).expect("remove test state");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(stderr.contains("vehicles.json"), "stderr: {stderr}");
    assert_eq!(kept, truncated);
}
