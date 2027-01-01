//! Try both commands on real bugs that are already fixed, and on findings they must refuse.
//! Needs Docker. The first run takes about 15 minutes, most of it building rust-payjoin twice.

use serde_json::{Value, json};
use std::{
    env,
    ffi::OsStr,
    fs::{self, File, Permissions},
    os::unix::{ffi::OsStrExt, fs::PermissionsExt},
    path::{Path, PathBuf},
    process::{self, Command, Stdio},
};

/// Run the program and return its exit code and everything it prints.
fn swarm_review(args: &[&str]) -> (Option<i32>, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_swarm-review"))
        .args(args)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout) + String::from_utf8_lossy(&output.stderr);
    println!("{args:?}\n{text}");
    (output.status.code(), text.into())
}

/// Run the program and return the last line it prints.
fn answer(args: &[&str]) -> String {
    let (_, text) = swarm_review(args);
    text.lines().last().unwrap_or_default().into()
}

fn docker(args: &[&str], input: Stdio) -> Vec<u8> {
    let output = Command::new("docker")
        .args(args)
        .stdin(input)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

fn build(image: &str, project: &str, commit: &str) {
    let file = File::open(format!("projects/{project}.Dockerfile")).unwrap();
    docker(
        &[
            "build",
            "-q",
            "-t",
            image,
            "--build-arg",
            &format!("COMMIT={commit}"),
            "-",
        ],
        file.into(),
    );
}

/// Build `image` with more lines on top of `from`.
fn extend(image: &str, from: &str, lines: &str) {
    let folder = folder(image);
    let file = folder.0.join("Dockerfile");
    fs::write(&file, format!("FROM {from}\n{lines}\n")).unwrap();
    docker(
        &["build", "-q", "-t", image, "-"],
        File::open(file).unwrap().into(),
    );
}

/// An empty folder for one test in one run, deleted when the test ends.
struct Folder(PathBuf);

fn folder(name: &str) -> Folder {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", process::id()));
    fs::create_dir(&folder).unwrap();
    Folder(folder)
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn finding(name: &str) -> Value {
    serde_json::from_slice(&fs::read(format!("findings/{name}/finding.json")).unwrap()).unwrap()
}

#[test]
fn findings_before_and_after_their_fix() {
    for (project, name, fix) in [
        (
            "cryobrick",
            "cryobrick-psbt-import",
            "da66b5e171f407ac63c0989a259eb3e603ffb847",
        ),
        (
            "embit",
            "embit-cut-off-number",
            "ff98e0f34661773c37bdf4bdbbaa282992627b27",
        ),
        (
            "embit",
            "embit-extra-space",
            "9c305f1bb77491bd91f66f89cabe64f720b7ef45",
        ),
        (
            "embit",
            "embit-version-order",
            "04ef596288eec7ec1be408db3522b8bd358d5955",
        ),
        (
            "rust-payjoin",
            "rust-payjoin-fee-overflow",
            "cb915d083bdb7e07f1add8f3d9b917d7bffd371e",
        ),
    ] {
        let json = finding(name);
        let text = |field: &str| json[field].as_str().unwrap();
        let (before, after) = (format!("{name}:before"), format!("{name}:after"));
        build(&before, project, text("commit"));
        build(&after, project, fix);
        let expected = if name == "embit-extra-space" {
            "FAILS_AS_CLAIMED_AND_PASSES_WITH_FIX"
        } else {
            "FAILS_AS_CLAIMED"
        };
        assert_eq!(
            answer(&["check", &before, &format!("findings/{name}")]),
            expected
        );
        let patch = format!("findings/{name}/test.patch");
        assert_eq!(
            answer(&[
                "reproduce",
                &after,
                &patch,
                text("command"),
                text("failure")
            ]),
            "DOESNT_FAIL"
        );
    }
}

#[test]
fn findings_that_are_refused() {
    let name = "embit-extra-space";
    let good = finding(name);
    let image = "embit-extra-space:refused";
    build(image, "embit", good["commit"].as_str().unwrap());
    let folder = folder("bad");
    let bad = &folder.0;
    let path = bad.to_str().unwrap();
    let check = |json: &str, reason: &str| {
        fs::write(bad.join("finding.json"), json).unwrap();
        assert_eq!(
            answer(&["check", image, path]),
            format!("REFUSED: {reason}")
        );
    };

    let no_patch = format!("{path}/test.patch isn't a file, or is empty");
    check(&good.to_string(), &no_patch);
    // The format is checked before Docker starts.
    assert_eq!(
        answer(&["check", "no-such-image", path]),
        format!("REFUSED: {no_patch}")
    );
    fs::create_dir(bad.join("test.patch")).unwrap();
    check(&good.to_string(), &no_patch);
    fs::remove_dir(bad.join("test.patch")).unwrap();
    fs::copy(
        format!("findings/{name}/test.patch"),
        bad.join("test.patch"),
    )
    .unwrap();

    const NOT_TEXT: &str = r#"value does not match "^[^\u0000]*[^\s\u0000][^\u0000]*$""#;
    let code = "words = mnemonic.strip().split()";
    for (field, value, reason) in [
        (
            "file",
            json!("src/embit/bip93.py"),
            "there is no file src/embit/bip93.py",
        ),
        ("file", json!("src/embit"), "there is no file src/embit"),
        (
            "line",
            json!(14),
            &format!("line 14 of src/embit/bip39.py doesn't say: {code}"),
        ),
        (
            "line",
            json!(9999),
            &format!("line 9999 of src/embit/bip39.py doesn't say: {code}"),
        ),
        (
            "line",
            json!(13.0),
            "line and reports must be whole numbers, in digits only",
        ),
        (
            "line",
            json!("13"),
            "line: value is not of type \"integer\"",
        ),
        (
            "code",
            json!("x\nFAILS_AS_CLAIMED"),
            "line 13 of src/embit/bip39.py doesn't say: x FAILS_AS_CLAIMED",
        ),
        ("failure", json!("\0 "), &format!("failure: {NOT_TEXT}")),
        (
            "commit",
            json!("9c305f1bb77491bd91f66f89cabe64f720b7ef45"),
            "commit isn't the one in the image",
        ),
        (
            "reports",
            json!([9042]),
            "\"environment\" is a required property",
        ),
        (
            "security",
            json!("yes"),
            "security: value is not of type \"boolean\"",
        ),
        (
            "security",
            json!(true),
            "\"severity\" is a required property",
        ),
        (
            "severity",
            json!("urgent"),
            "severity: value is not one of \"low\", \"medium\" or 2 other candidates",
        ),
        ("upstream", json!(""), &format!("upstream: {NOT_TEXT}")),
    ] {
        let mut json = good.clone();
        json[field] = value;
        check(&json.to_string(), reason);
    }
    let mut json = good.clone();
    json["reports"] = json!([9042]);
    json["environment"] = json!("iPhone 15, iOS 26.6.1");
    check(&json.to_string(), "\"security\" is a required property");
    json["security"] = json!(false);
    for (reports, reason) in [
        (json!([]), "reports: value has less than 1 item"),
        (
            json!(["9042"]),
            "reports/0: value is not of type \"integer\"",
        ),
        (
            json!([9042.0]),
            "line and reports must be whole numbers, in digits only",
        ),
        (
            json!([1e30]),
            "reports/0: value is greater than or equal to the maximum of 1000000000",
        ),
    ] {
        let mut json = json.clone();
        json["reports"] = reports;
        check(&json.to_string(), reason);
    }
    json["severity"] = json!("low");
    check(
        &json.to_string(),
        "severity: False schema does not allow value",
    );
    let mut json = good.clone();
    json["severity"] = json!("low");
    check(
        &json.to_string(),
        "severity: False schema does not allow value",
    );
    let mut json = good.clone();
    json.as_object_mut().unwrap().remove("failure");
    check(&json.to_string(), "\"failure\" is a required property");
    // The file isn't text, and U+FFFD often stands in for bytes that can't be shown.
    let file = "src/embit/util/prebuilt/libsecp256k1_darwin_arm64.dylib";
    let mut json = good.clone();
    json["file"] = json!(file);
    json["line"] = json!(1);
    json["code"] = json!("\u{fffd}");
    check(
        &json.to_string(),
        &format!("line 1 of {file} doesn't say: \u{fffd}"),
    );
    check(
        &good.to_string().replace(":13,", ":13.000000000000001,"),
        "line: value is not of type \"integer\"",
    );
    check(
        "\"no finding\"",
        "finding.json is missing, or isn't one JSON object",
    );
    check(
        &format!("{{}} {good}"),
        "finding.json is missing, or isn't one JSON object",
    );
}

/// Too few and too many for each command, and some that no command takes. This doesn't need Docker.
#[test]
fn wrong_arguments() {
    for args in [
        &[][..],
        &["unknown"],
        &["unknown", "image"],
        &["check"],
        &["check", "image", "finding", "more"],
        &["reproduce", "image", "patch", "command"],
        &[
            "reproduce",
            "image",
            "patch",
            "command",
            "failure",
            "fix",
            "more",
        ],
        &["fetch", "owner/name", "1"],
        &["fetch", "owner/name", "1", "folder", "more"],
    ] {
        prints_usage(&args.iter().map(OsStr::new).collect::<Vec<_>>());
    }
    // Not UTF-8.
    prints_usage(&[OsStr::new("check"), OsStr::from_bytes(b"\xff")]);
}

fn prints_usage(args: &[&OsStr]) {
    let output = Command::new(env!("CARGO_BIN_EXE_swarm-review"))
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{args:?}");
    assert!(output.stdout.is_empty(), "{args:?}");
    assert!(output.stderr.starts_with(b"USAGE\n"), "{args:?}");
}

/// The example in finding.schema.json passes the format check, which then asks for the patch.
#[test]
fn example_in_schema() {
    let schema: Value =
        serde_json::from_slice(&fs::read("prompts/finding.schema.json").unwrap()).unwrap();
    let folder = folder("example");
    fs::write(
        folder.0.join("finding.json"),
        schema["examples"][0].to_string(),
    )
    .unwrap();
    let path = folder.0.to_str().unwrap();
    assert_eq!(
        answer(&["check", "no-such-image", path]),
        format!("REFUSED: {path}/test.patch isn't a file, or is empty")
    );
}

/// A fix can be refused, or not work. With `upstream`, it changes the project's copy of the other repository.
#[test]
fn fixes() {
    let name = "embit-extra-space";
    let mut json = finding(name);
    let image = "embit-extra-space:fixes";
    build(image, "embit", json["commit"].as_str().unwrap());
    let folder = folder("fixes");
    let path = folder.0.to_str().unwrap();
    let read = |file: &str| fs::read_to_string(format!("findings/{name}/{file}")).unwrap();
    let write = |file: &str, text: &str| fs::write(folder.0.join(file), text).unwrap();
    write("test.patch", &read("test.patch"));
    write("finding.json", &json.to_string());

    let good = read("fix.patch");
    let file = "src/embit/bip39.py";
    let four = "+    pass\n".repeat(3) + "+    words = mnemonic.split(\" \")";
    let long = good
        .replace("+    words = mnemonic.split(\" \")", &four)
        .replace("+10,7", "+10,10");
    for (fix, expected) in [
        (
            String::new(),
            format!("REFUSED: {path}/fix.patch isn't a file, or is empty"),
        ),
        (
            "not a patch\n".into(),
            "REFUSED: the fix isn't a patch for this code".into(),
        ),
        (
            good.replace("Jimmy", "Another"),
            "REFUSED: the fix isn't a patch for this code".into(),
        ),
        (
            long,
            "REFUSED: the fix adds or removes more than three lines".into(),
        ),
        (
            "--- a/src/embit/bip32.py\n+++ b/src/embit/bip32.py\n@@ -1,4 +1,3 @@\n-from . import ec\n from .base import EmbitKey, EmbitError\n from .misc import copy, const, secp256k1\n from .networks import NETWORKS\n".into(),
            format!("REFUSED: the fix changes src/embit/bip32.py, not only {file}"),
        ),
        (
            good.replace("split(\" \")", "split( )"),
            "FAILS_AS_CLAIMED_BUT_FAILS_WITH_FIX".into(),
        ),
        (
            good.clone(),
            "FAILS_AS_CLAIMED_AND_PASSES_WITH_FIX".into(),
        ),
    ] {
        write("fix.patch", &fix);
        assert_eq!(answer(&["check", image, path]), expected);
        assert!(folder.0.join("fix.patch").exists());
    }

    // With this fix, the test's process ends as if the command couldn't run.
    let stops = good.replace(
        "words = mnemonic.split(\" \")",
        "__import__(\"os\")._exit(126)",
    );
    write("fix.patch", &stops);
    let left_out =
        "The test couldn't run with the fix, so the fix is left out.\nFAILS_AS_CLAIMED\n";
    let (code, text) = swarm_review(&["check", image, path]);
    assert_eq!(code, Some(0));
    assert!(text.ends_with(left_out));
    assert!(!folder.0.join("fix.patch").exists());

    // The format check refuses this fix, but `reproduce` can still get one that it can't apply.
    let patch = format!("{path}/test.patch");
    let fix = format!("{path}/fix.patch");
    let text = |field: &str| json[field].as_str().unwrap();
    let (command, failure) = (text("command"), text("failure"));
    let reproduce = || answer(&["reproduce", image, &patch, command, failure, &fix]);
    write("fix.patch", &good.replace("Jimmy", "Another"));
    assert_eq!(reproduce(), "FAILS_AS_CLAIMED");
    // It is the user's own file.
    assert!(Path::new(&fix).exists());
    write("fix.patch", "");
    assert_eq!(
        reproduce(),
        format!("REFUSED: {fix} isn't a file, or is empty")
    );

    // The test has the same line as the code, and would pass if the fix changed it there.
    let inline = "inline-test";
    extend(
        inline,
        image,
        r#"RUN printf "def add(x):\n    # 1\n    # 2\n    # 3\n    n = 1\n\n    return x + 2 * n\n" > add.py"#,
    );
    write(
        "test.patch",
        "--- a/add.py\n+++ b/add.py\n@@ -1,3 +1,8 @@\n+def test_add():\n+    n = 1\n+\n+    assert add(n) == 4\n+\n def add(x):\n     # 1\n     # 2\n",
    );
    write(
        "fix.patch",
        "--- a/add.py\n+++ b/add.py\n@@ -5,2 +5,2 @@\n-    n = 1\n+    n = 2\n \n",
    );
    let command = "pytest -q --no-cov add.py";
    assert_eq!(
        answer(&["reproduce", inline, &patch, command, "assert 3 == 4", &fix]),
        "FAILS_AS_CLAIMED_BUT_FAILS_WITH_FIX"
    );
    json["upstream"] = json!("https://github.com/diybitcoinhardware/embit");
    write("finding.json", &json.to_string());
    assert_eq!(
        answer(&["check", inline, path]),
        "REFUSED: the fix and the test are too close together in add.py"
    );
    write("test.patch", &read("test.patch"));
    write("fix.patch", &good);

    // The tests use a copy of src that isn't in the project's repository.
    extend(
        "upstream-copy",
        image,
        "RUN cp -r src copy\nENV PYTHONPATH=copy",
    );
    assert_eq!(
        answer(&["check", "upstream-copy", path]),
        format!("REFUSED: the fix changes {file}, which isn't upstream's")
    );
    // It changes the finding's own test, which isn't in the project's repository either.
    write(
        "fix.patch",
        "--- a/tests/tests/test_extra_space.py\n+++ b/tests/tests/test_extra_space.py\n@@ -13 +13 @@\n-        self.assertEqual(seed[:4].hex(), mnemonic_to_seed(phrase)[:4].hex())\n+        pass\n",
    );
    assert_eq!(
        answer(&["check", "upstream-copy", path]),
        "REFUSED: the fix isn't a patch for this code"
    );
    write(
        "fix.patch",
        "diff --git a/README.md b/copy/README.md\nsimilarity index 100%\nrename from README.md\nrename to copy/README.md\n",
    );
    assert_eq!(
        answer(&["check", "upstream-copy", path]),
        "REFUSED: the fix does more than change lines"
    );
    write("fix.patch", &good.replace("src/", "copy/"));
    assert_eq!(
        answer(&["check", "upstream-copy", path]),
        "FAILS_AS_CLAIMED_AND_PASSES_WITH_FIX"
    );
}

/// The code ends in a Windows line break, and finding.json starts with a byte order mark.
#[test]
fn finding_from_windows() {
    let name = "embit-extra-space";
    let mut json = finding(name);
    let image = "from-windows:before";
    build(image, "embit", json["commit"].as_str().unwrap());
    json["file"] = json!("secp256k1/Makefile");
    json["line"] = json!(1);
    json["code"] = json!("CROSS_DLL ?= 0\r");
    let folder = folder("from-windows");
    let folder = &folder.0;
    fs::write(folder.join("finding.json"), format!("\u{feff}{json}")).unwrap();
    let patch = format!("findings/{name}/test.patch");
    fs::copy(patch, folder.join("test.patch")).unwrap();
    assert_eq!(
        answer(&["check", image, folder.to_str().unwrap()]),
        "FAILS_AS_CLAIMED"
    );
}

#[test]
fn own_tests_that_fail() {
    build(
        "own-tests-fail:before",
        "embit",
        finding("embit-extra-space")["commit"].as_str().unwrap(),
    );
    extend(
        "own-tests-fail",
        "own-tests-fail:before",
        "LABEL test=false",
    );
    // Nothing about the finding's test, because it doesn't run.
    let text = "[swarm-review] The project's own tests\nThe project's own tests fail, so a new failure proves nothing.\nCOULDNT_RUN\n";
    assert_eq!(
        swarm_review(&["check", "own-tests-fail", "findings/embit-extra-space"]),
        (Some(0), text.into())
    );
    assert_eq!(
        swarm_review(&["check", "own-tests-fail"]),
        (Some(0), text.into())
    );
    let text = "REFUSED: the image has no label for the project's own tests\n";
    extend("no-own-tests", "own-tests-fail:before", "LABEL test=\"\"");
    assert_eq!(
        swarm_review(&["check", "no-own-tests"]),
        (Some(2), text.into())
    );
}

/// The format check, the project's own tests, the finding's test, and that test with the fix.
/// They run in this order, and `check` stops at the first one that fails.
#[test]
fn steps_of_check() {
    let name = "embit-extra-space";
    let mut json = finding(name);
    build("steps:before", "embit", json["commit"].as_str().unwrap());
    extend("steps", "steps:before", r#"LABEL test="echo own tests""#);
    let folder = folder("steps");
    let folder = &folder.0;
    for patch in ["test.patch", "fix.patch"] {
        fs::copy(format!("findings/{name}/{patch}"), folder.join(patch)).unwrap();
    }
    let check = |json: &Value| {
        fs::write(folder.join("finding.json"), json.to_string()).unwrap();
        swarm_review(&["check", "steps", folder.to_str().unwrap()])
    };

    // Without a finding, only the project's own tests run.
    let text = "[swarm-review] The project's own tests\nown tests\nOWN_TESTS_PASS\n";
    assert_eq!(swarm_review(&["check", "steps"]), (Some(0), text.into()));

    let (code, text) = check(&json);
    assert_eq!(code, Some(0));
    let own = "[swarm-review] The project's own tests\nown tests\n\n";
    let applied = "[swarm-review] The finding's test, test.patch applied\n";
    let mut rest = text.strip_prefix(&format!("{own}{applied}")).unwrap();
    for step in [
        "\nExit code: 1\n",
        "\n[swarm-review] The finding's test with the fix, fix.patch and test.patch applied\n",
        "\nExit code: 0\n",
    ] {
        rest = rest.split_once(step).unwrap().1;
    }
    assert_eq!(rest, "FAILS_AS_CLAIMED_AND_PASSES_WITH_FIX\n");

    // The finding's test doesn't fail as claimed, so it doesn't run with the fix.
    for (command, end) in [
        ("true", "Exit code: 0\nDOESNT_FAIL\n"),
        ("exit 3", "Exit code: 3\nCOULDNT_RUN\n"),
    ] {
        json["command"] = json!(command);
        assert_eq!(check(&json), (Some(0), format!("{own}{applied}\n{end}")));
    }

    // A heading of ours isn't the test's output.
    let patch = format!("findings/{name}/test.patch");
    let (_, text) = swarm_review(&["reproduce", "steps", &patch, "exit 1", "applied"]);
    assert!(text.contains(applied) && text.ends_with("\nCOULDNT_RUN\n"));

    // The patch doesn't apply, so the heading doesn't say that it did.
    let broken = folder.join("broken.patch");
    fs::write(&broken, "not a patch\n").unwrap();
    let broken = broken.to_str().unwrap();
    let (_, text) = swarm_review(&["reproduce", "steps", broken, "true", "failure"]);
    assert!(text.contains("[swarm-review] The finding's test\n") && !text.contains("applied"));

    // The format is wrong, so no test runs.
    json["commit"] = json!("0".repeat(40));
    let text = "REFUSED: commit isn't the one in the image\n";
    assert_eq!(check(&json), (Some(2), text.into()));

    // Docker fails, because there is no such image.
    let (code, _) = swarm_review(&["reproduce", "no-such-image", &patch, "true", "failure"]);
    assert_eq!(code, Some(2));
}

/// Docker stops in the middle of `check`. That says nothing about the finding or its fix.
#[test]
fn docker_stops() {
    let name = "embit-extra-space";
    let image = "docker-stops:before";
    build(image, "embit", finding(name)["commit"].as_str().unwrap());
    let folder = folder("docker-stops");
    let docker = folder.0.join("docker");
    let script = "#!/bin/sh\nPATH=$REAL_PATH\ncase \"$*\" in *\"$STOPS_AT\"*) eval \"$HOW\" ;; esac\nexec docker \"$@\"\n";
    fs::write(&docker, script).unwrap();
    // `docker run` ends with 1 if Docker is off, like git if a patch doesn't fit.
    let off = ("echo off >&2; exit 1", "off\n");
    // This step still works, but the next one can't start the program.
    let gone = (
        "chmod -x \"$0\"",
        "docker: Permission denied (os error 13)\n",
    );
    let run = |step: &str, how: &str, args: &[&str]| {
        fs::set_permissions(&docker, Permissions::from_mode(0o755)).unwrap();
        Command::new(env!("CARGO_BIN_EXE_swarm-review"))
            .env("REAL_PATH", env::var("PATH").unwrap())
            .env("PATH", &folder.0)
            .env("STOPS_AT", step)
            .env("HOW", how)
            .args(args)
            .output()
            .unwrap()
    };
    let path = format!("findings/{name}");
    for (step, (how, error)) in [
        ("rev-parse", off),
        ("cat-file", off),
        ("--numstat", off),
        ("cksum", off),
        ("rev-parse", gone),
        ("cat-file", gone),
        ("--numstat", gone),
    ] {
        let output = run(step, how, &["check", image, &path]);
        assert_eq!(String::from_utf8_lossy(&output.stderr), error, "{step}");
        assert_eq!(output.stdout, b"COULDNT_RUN\n", "{step}");
    }

    // The finding's test runs, and then Docker fails, before or during the run with the fix.
    let copy = folder.0.join("finding");
    fs::create_dir(&copy).unwrap();
    for file in ["finding.json", "test.patch", "fix.patch"] {
        fs::copy(format!("{path}/{file}"), copy.join(file)).unwrap();
    }
    let second = |end: &str| {
        format!("[ -e \"$0\"'.{end}' ] && {{ echo off; {end}; }}; touch \"$0\"'.{end}'")
    };
    for (how, error) in [
        (second("exit 1"), "off\n"),
        (second("exit 125"), "off\n"),
        (second("kill -9 $$"), "off\n"),
        (gone.0.into(), gone.1.trim_end()),
    ] {
        let output = run("log=", &how, &["check", image, copy.to_str().unwrap()]);
        let text = String::from_utf8_lossy(&output.stdout);
        let end = format!("the fix\n{error}\nExit code: 125\nCOULDNT_RUN\n");
        assert!(text.ends_with(&end), "{how}\n{text}");
        assert!(copy.join("fix.patch").exists(), "{how}");
    }
}

#[test]
fn empty_settings_count_as_not_set() {
    let commit = finding("embit-extra-space")["commit"].clone();
    build("empty-labels:before", "embit", commit.as_str().unwrap());
    extend(
        "empty-labels",
        "empty-labels:before",
        r#"LABEL test="" memory="""#,
    );
    let output = Command::new(env!("CARGO_BIN_EXE_swarm-review"))
        .env("TIMEOUT", "")
        .args(["check", "empty-labels", "findings/embit-extra-space"])
        .output()
        .unwrap();
    assert!(
        output
            .stdout
            .ends_with(b"FAILS_AS_CLAIMED_AND_PASSES_WITH_FIX\n")
    );
}

/// cryobrick's extra comma, before and after the fix, and tests that can't give an answer.
#[test]
fn extra_comma() {
    build(
        "comma-before",
        "cryobrick",
        "33410260e6949ef86e388f428bcf63e6200dcc51",
    );
    build(
        "comma-fixed",
        "cryobrick",
        "089235ee1642487b5d4f24394997f7ff99985a49",
    );
    // The fix added the check. Remove it, so the test's patch applies before and after the fix.
    extend("comma-after", "comma-fixed", "RUN rm check-es2015.js");

    let folder = folder("comma");
    let work = &folder.0;
    let show = [
        "run",
        "--rm",
        "comma-fixed",
        "git",
        "show",
        "--format=",
        "HEAD",
        "--",
        "check-es2015.js",
    ];
    fs::write(work.join("check"), docker(&show, Stdio::null())).unwrap();
    fs::write(work.join("broken"), "not a patch\n").unwrap();
    // Git warns about the space at the end of the line.
    let quote =
        "--- /dev/null\n+++ b/note.js\n@@ -0,0 +1 @@\n+// NOT ES2015: js/screens/home.js:113 \n";
    fs::write(work.join("quote"), quote).unwrap();

    let comma = "NOT ES2015: js/screens/home.js:113";
    let try_it = |expected: &str, image: &str, patch: &str, command: &str, failure: &str| {
        let patch = work.join(patch);
        assert_eq!(
            answer(&[
                "reproduce",
                image,
                patch.to_str().unwrap(),
                command,
                failure
            ]),
            expected
        );
    };
    let before =
        |expected: &str, command: &str| try_it(expected, "comma-before", "check", command, comma);

    let test = "node check-es2015.js";
    before("FAILS_AS_CLAIMED", test);
    try_it("DOESNT_FAIL", "comma-after", "check", test, comma);
    try_it("COULDNT_RUN", "comma-before", "broken", test, comma);
    try_it(
        "REFUSED: the patch contains the failure text",
        "comma-before",
        "quote",
        "node missing.js",
        comma,
    );
    try_it(
        "COULDNT_RUN",
        "comma-before",
        "quote",
        "node missing.js",
        "adds whitespace errors",
    );
    before(
        "COULDNT_RUN",
        "echo '}' >>check-es2015.js; node check-es2015.js",
    );
    before("COULDNT_RUN", "rm -r ../node_modules; node check-es2015.js");
    // With internet access, this one would pass.
    before(
        "COULDNT_RUN",
        "git ls-remote https://github.com/cryobrick/compass",
    );
    before("COULDNT_RUN", "node check-es2015.js; kill 1; sleep 9");
    before(
        "FAILS_AS_CLAIMED",
        "yes | head -c 1100000; node check-es2015.js",
    );
    before(
        "FAILS_AS_CLAIMED",
        "for i in $(seq 400); do (true &); done; node check-es2015.js",
    );
    try_it(
        "FAILS_AS_CLAIMED",
        "comma-before",
        "check",
        "echo it broke; exit 1",
        "it broke\n",
    );
    // The second line alone is in the patch. That is fine, because the text is compared as a whole.
    let streams = "echo checking home.js; echo 'NOT ES2015: ' >&2; echo; echo >&2; exit 1";
    try_it(
        "FAILS_AS_CLAIMED",
        "comma-before",
        "check",
        streams,
        "checking home.js\nNOT ES2015: ",
    );

    // Freezes the timer and never ends.
    let output = Command::new(env!("CARGO_BIN_EXE_swarm-review"))
        .env("TIMEOUT", "5")
        .args([
            "reproduce",
            "comma-before",
            work.join("check").to_str().unwrap(),
        ])
        .args(["kill -STOP $PPID; while :; do :; done", comma])
        .output()
        .unwrap();
    assert!(output.stdout.ends_with(b"COULDNT_RUN\n"));
}
