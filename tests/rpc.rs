//! 使用合成宿主握手，验证实际插件进程能在 CPR 3.70 和 3.71 的协议下启动

use gateway_plugin_sdk::{
    Capability, Frame, Handshake, Manifest, Message,
    client::{read_frame, write_frame},
};
use std::{
    io::Write,
    process::{Command, Stdio},
};

#[tokio::test]
async fn plugin_accepts_rpc_v9() {
    let manifest = Manifest::from_author_slice(include_bytes!("../plugin.json")).unwrap();
    assert_eq!(manifest.contributes[&Capability::Management].version, 2);
    assert_eq!(manifest.contributes[&Capability::Maintenance].version, 1);

    // 取目标宿主允许的协议号，避免跟随错误的 SDK 版本一起变化
    let handshake = Handshake {
        protocol_version: 9,
        artifact_sha256: "a".repeat(64),
        plugin_id: manifest.plugin_id().unwrap(),
        instance_id: "test-instance".into(),
        generation: 1,
        incarnation: "test-session".into(),
        configuration: serde_json::json!({}),
        contributes: manifest.contributes,
    };
    let mut input = Vec::new();
    for message in [Message::Hello { handshake }, Message::Shutdown] {
        write_frame(&mut input, &Frame::control(message))
            .await
            .unwrap();
    }
    let mut plugin = Command::new(env!("CARGO_BIN_EXE_key-reset-follow"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    plugin.stdin.take().unwrap().write_all(&input).unwrap();
    let output = plugin.wait_with_output().unwrap();
    assert!(output.status.success(), "{}", output.status);
    let ready = read_frame(&mut output.stdout.as_slice()).await.unwrap();
    assert!(matches!(
        ready.message,
        Message::Ready { protocol_version: 9, incarnation, .. } if incarnation == "test-session"
    ));
}
