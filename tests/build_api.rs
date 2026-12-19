use cargo_zigbuild::Build;

#[test]
fn build_can_still_be_constructed_with_the_existing_public_fields() {
    let build = Build {
        cargo: Default::default(),
        disable_zig_linker: false,
        enable_zig_ar: true,
        macosx_deployment_target: None,
    };

    assert!(build.enable_zig_ar);
}
