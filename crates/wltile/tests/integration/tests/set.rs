use super::find_output;
use crate::harness::Compositor;

#[test]
fn set_scale_is_reflected_in_compositor() {
    let mut comp = Compositor::new();
    let h1 = comp.add_output();

    let out = comp.run_wltile(&["set", h1.as_str(), "scale", "2"]);
    assert!(
        out.status.success(),
        "expected `set {h1} scale 2` to succeed, but it failed with stderr: {}",
        String::from_utf8_lossy(&out.stderr),
    );

    let outputs = comp.outputs();
    let h1 = find_output(&outputs, &h1);
    assert!(
        (h1.scale - 2.0).abs() < 0.01,
        "expected the compositor to report the output's scale as 2.0, got {}",
        h1.scale,
    );
}

/// Headless outputs report no make or serial number to share, so the empty
/// expression, which matches every output, stands in for a make two monitors
/// have in common.
#[test]
fn set_rejects_an_expression_matching_several_outputs() {
    let mut comp = Compositor::new();
    let h1 = comp.add_output();
    let h2 = comp.add_output();

    let out = comp.run_wltile(&["set", "", "scale", "2"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success(),
        "expected an ambiguous `set` to fail, but it succeeded with stderr: {stderr}",
    );
    assert!(
        stderr.contains("matches several outputs") && stderr.contains(&format!("{h1}, {h2}")),
        "expected the error to name {h1} and {h2}, got stderr: {stderr}",
    );

    let outputs = comp.outputs();
    for name in [&h1, &h2] {
        let output = find_output(&outputs, name);
        assert!(
            (output.scale - 1.0).abs() < 0.01,
            "expected {name} to keep its scale of 1.0, got {}",
            output.scale,
        );
    }
}

#[test]
fn set_active_false_disables_output_in_compositor() {
    let mut comp = Compositor::new();
    let h1 = comp.add_output();

    let out = comp.run_wltile(&["set", h1.as_str(), "active", "false"]);
    assert!(
        out.status.success(),
        "expected `set {h1} active false` to succeed, but it failed with stderr: {}",
        String::from_utf8_lossy(&out.stderr),
    );

    let outputs = comp.outputs();
    let h1 = find_output(&outputs, &h1);
    assert!(
        !h1.active,
        "expected the compositor to report the output as inactive after `set active false`",
    );
}

#[test]
fn set_active_true_reenables_disabled_output_in_compositor() {
    let mut comp = Compositor::new();
    let h1 = comp.add_output();
    comp.disable_output(&h1);

    let out = comp.run_wltile(&["set", h1.as_str(), "active", "true"]);
    assert!(
        out.status.success(),
        "expected `set {h1} active true` to succeed, but it failed with stderr: {}",
        String::from_utf8_lossy(&out.stderr),
    );

    let outputs = comp.outputs();
    let h1 = find_output(&outputs, &h1);
    assert!(
        h1.active,
        "expected the compositor to report the output as active after `set active true`",
    );
}
