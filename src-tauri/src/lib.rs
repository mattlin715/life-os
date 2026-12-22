#[cfg(any(target_os = "android", test))]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
mod android_m1;
#[cfg(any(target_os = "android", test))]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
mod android_m2a;
#[cfg(any(target_os = "android", test))]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
mod android_m2b;
#[cfg(any(target_os = "android", test))]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
mod android_m2c;
#[cfg(all(any(target_os = "android", test), feature = "android-pilot-online"))]
mod android_pilot_model;
#[cfg(all(any(target_os = "android", test), feature = "android-pilot-online"))]
mod android_pilot_credentials;
#[cfg(all(test, feature = "android-pilot-online"))]
#[path = "../build_support/pilot_credentials_inputs.rs"]
mod pilot_credentials_inputs;
#[allow(dead_code)]
mod filesystem_safety;
#[cfg(all(
    not(target_os = "android"),
    any(feature = "desktop-schema-v5", feature = "founder-schema-v5")
))]
mod schema_v5_founder_activation;
mod schema_v5_fresh_base;
#[allow(dead_code)]
mod schema_v5_migration;

#[cfg(all(feature = "android-a-platform-proof", not(all(target_os = "android", feature = "android-v15-understanding-a"))))]
compile_error!("The platform-proof facade requires the isolated Android A target.");
#[cfg(all(test, not(target_os = "android"), feature = "founder-schema-v5"))]
#[path = "../tests/diagnostics/reflection_generation_capture.rs"]
mod reflection_generation_capture;
#[cfg(all(test, not(target_os = "android")))]
#[path = "../tests/diagnostics/reflection_generation_additions.rs"]
mod reflection_generation_additions;
#[cfg(all(test, not(target_os = "android")))]
#[path = "../tests/diagnostics/reflection_projection_ordering.rs"]
mod reflection_projection_ordering;
#[cfg(all(not(target_os = "android"), feature = "desktop-schema-v5"))]
mod schema_v5_prepared_recovery;
#[cfg(not(target_os = "android"))]
mod sqlite;

#[cfg(not(target_os = "android"))]
mod desktop_runtime;

#[cfg(not(target_os = "android"))]
pub fn run() {
    desktop_runtime::run();
}

#[cfg(all(target_os = "android", feature = "android-pilot", debug_assertions))]
compile_error!("The Android pilot must be built without debug assertions.");

#[cfg(all(feature = "android-v15-understanding-a", any(feature = "android-pilot", feature = "android-pilot-online", feature = "desktop-schema-v5", feature = "founder-schema-v5")))]
compile_error!("The isolated Android A feature cannot be combined with Pilot, desktop or Founder activation.");

#[cfg(all(target_os = "android", feature = "android-v15-understanding-a"))]
const _: () = assert!(
    !tauri::is_dev(),
    "The offline Android A APK must use Tauri custom-protocol, not the mobile dev-server proxy."
);

#[cfg(all(target_os = "android", feature = "android-v15-understanding-a"))]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(std::sync::Arc::new(schema_v5_migration::a_f1_host::android::AndroidState::default()))
        .invoke_handler(tauri::generate_handler![
            schema_v5_migration::a_f1_host::android::v15_a_storage_status,
            schema_v5_migration::a_f1_host::android::v15_a_moment_list,
            schema_v5_migration::a_f1_host::android::v15_a_moment_get,
            schema_v5_migration::a_f1_host::android::v15_a_understanding_list,
            schema_v5_migration::a_f1_host::android::v15_a_understanding_get,
            schema_v5_migration::a_f1_host::android::v15_a_understanding_by_moment,
            schema_v5_migration::a_f1_host::android::v15_a_begin_edit,
            schema_v5_migration::a_f1_host::android::v15_a_abandon_edit,
            schema_v5_migration::a_f1_host::android::v15_a_submit,
            schema_v5_migration::a_f1_host::android::v15_a_operation_status,
            schema_v5_migration::a_f1_host::android::v15_a_operation_list,
            schema_v5_migration::a_f1_host::android::v15_a_resolve_pending,
            schema_v5_migration::a_f1_host::android::v15_a_acknowledge_operation,
        ])
        .run(tauri::generate_context!())
        .expect("error while running the isolated synthetic Android A candidate");
}

#[cfg(all(feature="android-v15-full",any(feature="android-v15-understanding-a",feature="android-pilot",feature="desktop-schema-v5",feature="founder-schema-v5")))]
compile_error!("Full must use a separate target without older activation features.");

#[cfg(all(target_os="android",feature="android-v15-full"))]
mod full_mobile;
#[cfg(all(target_os="android",feature="android-v15-full"))]
const _: () = assert!(!tauri::is_dev(), "Core requires its own embedded assets.");

#[cfg(all(target_os="android",feature="android-v15-full"))]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(full_mobile::init())
        .manage(std::sync::Arc::new(schema_v5_migration::a_f1_host::android::AndroidState::default()))
        .invoke_handler(tauri::generate_handler![
            schema_v5_migration::a_f1_host::android::v15_core,
        ])
        .run(tauri::generate_context!())
        .expect("isolated Core startup failed");
}

#[cfg(all(target_os = "android", not(any(feature = "android-v15-understanding-a", feature="android-v15-full"))))]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(feature = "android-pilot-online")]
    let builder = builder.manage(android_pilot_model::ModelSession::default())
        .plugin(android_pilot_credentials::init());
    builder
        .invoke_handler(tauri::generate_handler![
            #[cfg(not(feature = "android-pilot"))]
            android_m2a::m2a_storage_status,
            #[cfg(not(feature = "android-pilot"))]
            android_m2a::m2a_create_experience,
            #[cfg(not(feature = "android-pilot"))]
            android_m2a::m2a_list_experiences,
            #[cfg(not(feature = "android-pilot"))]
            android_m2a::m2a_get_experience,
            #[cfg(not(feature = "android-pilot"))]
            android_m2a::m2a_get_locale_preference,
            #[cfg(not(feature = "android-pilot"))]
            android_m2a::m2a_set_locale_preference,
            #[cfg(not(feature = "android-pilot"))]
            android_m2b::m2b_storage_status,
            #[cfg(not(feature = "android-pilot"))]
            android_m2b::m2b_create_experience,
            #[cfg(not(feature = "android-pilot"))]
            android_m2b::m2b_list_experiences,
            #[cfg(not(feature = "android-pilot"))]
            android_m2b::m2b_get_experience,
            #[cfg(not(feature = "android-pilot"))]
            android_m2b::m2b_mutate_experience,
            #[cfg(not(feature = "android-pilot"))]
            android_m2b::m2b_get_locale_preference,
            #[cfg(not(feature = "android-pilot"))]
            android_m2b::m2b_set_locale_preference,
            android_m2c::m2c_storage_status,
            android_m2c::m2c_create_experience,
            android_m2c::m2c_list_experiences,
            android_m2c::m2c_get_experience,
            android_m2c::m2c_mutate_experience,
            android_m2c::m2c_get_locale_preference,
            android_m2c::m2c_set_locale_preference,
            android_m2c::m2c_artifact_snapshot,
            android_m2c::m2c_generate_questions,
            android_m2c::m2c_mutate_artifact,
            #[cfg(feature = "android-pilot-online")]
            android_pilot_model::pilot_model_has_key,
            #[cfg(feature = "android-pilot-online")]
            android_pilot_model::pilot_model_key_status,
            #[cfg(feature = "android-pilot-online")]
            android_pilot_model::pilot_model_set_key,
            #[cfg(feature = "android-pilot-online")]
            android_pilot_model::pilot_model_clear_key,
            #[cfg(feature = "android-pilot-online")]
            android_pilot_model::pilot_model_ask,
            #[cfg(feature = "android-pilot-online")]
            android_pilot_model::pilot_model_feedback,
            #[cfg(feature = "android-pilot-online")]
            android_pilot_model::pilot_model_save,
        ])
        .run(tauri::generate_context!())
        .expect("error while running the isolated Life OS Android M2-A direct-v5 review app");
}
