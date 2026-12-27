use arqen::thingd::{EventPageOptions, MemoryThingdBackend, ScopedThingdBackend, ThingdBackend};
use serde_json::json;
use std::sync::Arc;

#[tokio::test]
async fn pages_keep_a_stable_snapshot_and_reject_other_scopes() {
    check_pages(Arc::new(MemoryThingdBackend::new())).await;
}

#[cfg(feature = "thingd-native")]
#[tokio::test]
async fn native_pages_keep_a_stable_snapshot_and_reject_other_scopes() {
    check_pages(Arc::new(arqen::thingd::NativeThingdBackend::memory())).await;
}

async fn check_pages(source: Arc<dyn ThingdBackend>) {
    let first = ScopedThingdBackend::tenant(source.clone(), "first", "app");
    let second = ScopedThingdBackend::tenant(source, "second", "app");
    for n in 0..3 {
        first.append_event("audit", "test", json!(n)).await.unwrap();
    }
    let page = first
        .read_event_page(
            "audit",
            EventPageOptions {
                limit: Some(2),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(page.has_more);
    assert_eq!(page.events[0].data, json!(2));
    let options = EventPageOptions {
        cursor: page.next_cursor,
        limit: Some(2),
        since: None,
    };
    assert!(
        second
            .read_event_page("audit", options.clone())
            .await
            .is_err()
    );
    first.append_event("audit", "test", json!(3)).await.unwrap();
    let next = first.read_event_page("audit", options).await.unwrap();
    assert!(!next.has_more);
    assert_eq!(next.events.len(), 1);
    assert_eq!(next.events[0].data, json!(0));
    assert_eq!(next.events[0].stream, "audit");
}
