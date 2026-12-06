use super::*;

fn native_context() -> (TempDir, ControlledSyntheticRoot) {
    let base = tempfile::tempdir().unwrap();
    fs::set_permissions(base.path(), fs::Permissions::from_mode(0o700)).unwrap();
    let control = ControlledSyntheticRoot::fixture_native_context(&base.path().join("v15-a"));
    (base, control)
}

#[tokio::test]
async fn fresh_missing_or_empty_native_root_initializes_then_preserves_saved_reopen() {
    for exists in [false, true] {
        let (_base, control) = native_context();
        if exists {
            fs::create_dir(&control.root).unwrap();
            fs::set_permissions(&control.root, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let profile = super::super::fresh_entry::entry_with_hook(&control, AT, |_| Ok(()))
            .await
            .expect("a genuinely blank native root must initialize");
        assert_eq!(profile.receipt.schema_version, 15001);
        let owner = admit(&profile, Recovery::Preserve).await.unwrap();
        let mut connection = owner.read_connection().await.unwrap();
        for table in A_TABLES.iter().copied()
            .chain(SOURCE_TABLE_MANIFESTS.iter().map(|s| s.name))
            .chain(TARGET_TABLE_MANIFESTS.iter().map(|s| s.name)) {
            assert_eq!(count(&mut connection, &format!("SELECT COUNT(*) FROM {table}")).await.unwrap(), 0);
        }
        connection.close().await.unwrap();
        let saved = moment(&owner).await;
        drop(owner);
        let label = if exists { "fresh-empty-before-reopen" } else { "fresh-missing-before-reopen" };
        let before = snapshot(&profile, label);
        let reopened = super::super::fresh_entry::entry_with_hook(&control, LATER, |_| Ok(()))
            .await.unwrap();
        assert_eq!(reopened.receipt, profile.receipt);
        assert_eq!(snapshot(&reopened, &format!("{label}-after")), before);
        let owner = admit(&reopened, Recovery::Preserve).await.unwrap();
        assert_eq!(api::Api::new(owner).moment(saved.result_id.as_ref().unwrap(), None)
            .await.unwrap()["content"], "synthetic source");
    }
}
