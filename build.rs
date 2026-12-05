use vergen::EmitBuilder;

fn main() {
    EmitBuilder::builder()
        .build_timestamp()
        .cargo_target_triple()
        .rustc_semver()
        .emit()
        .expect("Failed to generate vergen output");
}
