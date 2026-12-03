//! 仅在 dbus-run-session 私有会话里运行，不替换用户桌面 watcher。
use mail_daemon::{Command, Tray};
use mail_protocol::{Command as Rpc, Reply, transport::Client};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};
use zbus::{
    blocking::{Connection, Proxy, connection::Builder},
    zvariant::{OwnedValue, Value},
};

#[derive(Default)]
struct State {
    host: bool,
    items: Vec<String>,
}
struct Watcher(Arc<Mutex<State>>);
#[zbus::interface(name = "org.kde.StatusNotifierWatcher")]
impl Watcher {
    fn register_status_notifier_item(&self, service: &str) {
        self.0.lock().unwrap().items.push(service.into());
    }
    #[zbus(property)]
    fn is_status_notifier_host_registered(&self) -> bool {
        self.0.lock().unwrap().host
    }
}

fn start_watcher(state: Arc<Mutex<State>>) -> Connection {
    Builder::session()
        .unwrap()
        .name("org.kde.StatusNotifierWatcher")
        .unwrap()
        .serve_at("/StatusNotifierWatcher", Watcher(state))
        .unwrap()
        .build()
        .unwrap()
}

fn wait_for_tray(client: &Client, expected: &str) {
    let deadline = Instant::now() + Duration::from_secs(12);
    loop {
        if let Ok(Reply::Status(status)) = client.request(Rpc::Status)
            && status.tray_status.contains(expected)
        {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "expected tray status: {expected}"
        );
        thread::sleep(Duration::from_millis(50));
    }
}

fn main() {
    assert_eq!(
        std::env::var("QINGMAIL_TEST_PRIVATE_BUS").as_deref(),
        Ok("1"),
        "Use a private dbus-run-session"
    );
    let (tx, rx) = mpsc::sync_channel(8);
    assert!(
        Tray::start(tx.clone()).is_err(),
        "missing watcher must not claim a tray"
    );
    let state = Arc::new(Mutex::new(State::default()));
    let bus = start_watcher(state.clone());
    assert!(
        Tray::start(tx.clone()).is_err(),
        "watcher with no host must not claim availability"
    );
    state.lock().unwrap().host = true;
    let tray = Tray::start(tx).unwrap();
    let name = state.lock().unwrap().items.last().unwrap().clone();
    let item = Proxy::new(
        &bus,
        name.as_str(),
        "/StatusNotifierItem",
        "org.kde.StatusNotifierItem",
    )
    .unwrap();
    assert_eq!(item.get_property::<String>("Status").unwrap(), "Active");
    assert_eq!(
        item.get_property::<String>("Category").unwrap(),
        "Communications"
    );
    let pixmap: Vec<(i32, i32, Vec<u8>)> = item.get_property("IconPixmap").unwrap();
    assert_eq!(pixmap[0].2.len(), (pixmap[0].0 * pixmap[0].1 * 4) as usize);
    let menu = Proxy::new(&bus, name.as_str(), "/Menu", "com.canonical.dbusmenu").unwrap();
    type Layout = (i32, HashMap<String, OwnedValue>, Vec<OwnedValue>);
    let (_, layout): (u32, Layout) = menu
        .call("GetLayout", &(0_i32, -1_i32, Vec::<String>::new()))
        .unwrap();
    assert_eq!(layout.2.len(), 2);
    item.call::<_, _, ()>("Activate", &(0_i32, 0_i32)).unwrap();
    assert_eq!(
        rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap(),
        Command::Open
    );
    menu.call::<_, _, ()>("Event", &(1_i32, "clicked", Value::from(0_i32), 0_u32))
        .unwrap();
    assert_eq!(
        rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap(),
        Command::Open
    );
    menu.call::<_, _, ()>("Event", &(2_i32, "clicked", Value::from(0_i32), 0_u32))
        .unwrap();
    assert_eq!(
        rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap(),
        Command::Quit
    );
    drop(tray);
    drop(menu);
    drop(item);
    bus.release_name("org.kde.StatusNotifierWatcher").unwrap();
    println!(
        "PASS: missing watcher; missing host; registered item properties/icon; menu layout; activate/open; menu quit (6 checks, private session bus)"
    );

    let root = tempfile::tempdir().unwrap();
    let mut config = mail_daemon::ipc::Config::isolated(root.path().join("daemon")).unwrap();
    config.tray = true;
    let client = Client::new(config.runtime_root.clone());
    let server = thread::spawn(move || {
        mail_daemon::ipc::Server::start(config)
            .unwrap()
            .run()
            .unwrap();
    });
    wait_for_tray(&client, "后台将重试");

    let delayed = Arc::new(Mutex::new(State::default()));
    let watcher = start_watcher(delayed.clone());
    wait_for_tray(&client, "桌面未提供托盘宿主");
    assert!(delayed.lock().unwrap().items.is_empty());
    delayed.lock().unwrap().host = true;
    wait_for_tray(&client, "后台托盘已注册");
    assert_eq!(delayed.lock().unwrap().items.len(), 1);

    // Replace the watcher before the daemon's next check.
    watcher
        .release_name("org.kde.StatusNotifierWatcher")
        .unwrap();
    let replacement = Arc::new(Mutex::new(State {
        host: true,
        ..State::default()
    }));
    let _replacement = start_watcher(replacement.clone());
    let deadline = Instant::now() + Duration::from_secs(12);
    while replacement.lock().unwrap().items.is_empty() {
        assert!(Instant::now() < deadline, "replacement did not get a tray");
        thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(
        delayed.lock().unwrap().items,
        replacement.lock().unwrap().items
    );
    assert!(matches!(
        client.request(Rpc::PrepareShutdown),
        Ok(Reply::Acknowledged)
    ));
    server.join().unwrap();
    println!(
        "PASS: daemon registered after a delayed watcher/host and registered again after replacement"
    );
}
