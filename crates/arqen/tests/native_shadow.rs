#![cfg(feature = "thingd-shadow")]

use arqen::thingd::native::{NativeThingdStore, ShadowConfig, ShadowState, engine};
use engine::ObjectStore;

#[test]
#[ignore = "requires an isolated PostgreSQL database in ARQEN_TEST_SHADOW_POSTGRES"]
fn native_shadow_restores_to_a_new_directory() {
    let connection = std::env::var("ARQEN_TEST_SHADOW_POSTGRES").expect("PostgreSQL URL required");
    let id = format!("arqen-test-{}", uuid::Uuid::new_v4());
    let root = std::env::temp_dir().join(&id);
    std::fs::create_dir(&root).unwrap();
    let options = engine::PersistentOpenOptions {
        shadow: Some(ShadowConfig::postgres(&connection, &id)),
        ..Default::default()
    };
    let store = NativeThingdStore::persistent_with_options(root.join("active"), options).unwrap();
    store
        .with_engine(|engine| match engine {
            arqen::thingd::native::NativeThingdEngine::Persistent(db) => {
                db.put_object(engine::MemoryObject::new("test", "one", r#"{"value":1}"#))
                    .unwrap();
            }
            _ => unreachable!(),
        })
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        let status = store.shadow_status().unwrap();
        if status.state == ShadowState::Ready && !status.unsynced_tail_at_risk {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "shadow did not become ready"
        );
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    let restored = root.join("restored");
    NativeThingdStore::restore_shadow(
        &connection,
        &id,
        &restored,
        engine::PersistentBackend::RocksDb,
        None,
    )
    .unwrap();
    assert!(
        NativeThingdStore::restore_shadow(
            &connection,
            &id,
            &restored,
            engine::PersistentBackend::RocksDb,
            None
        )
        .is_err()
    );
    let recovered = NativeThingdStore::persistent(&restored).unwrap();
    recovered
        .with_engine(|engine| match engine {
            arqen::thingd::native::NativeThingdEngine::Persistent(db) => {
                assert!(db.get_object("test", "one").unwrap().is_some());
            }
            _ => unreachable!(),
        })
        .unwrap();
    drop(recovered);
    drop(store);
    std::fs::remove_dir_all(root).unwrap();
}
