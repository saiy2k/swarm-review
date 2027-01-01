//! Try `check` and `reproduce` on real bugs that are already fixed, and on findings they must refuse.
//! Try `fetch` with stand-ins for `gh` and `curl`.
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
        assert_eq!(
            answer(&["check", &before, &format!("findings/{name}")]),
            "FAILS_AS_CLAIMED"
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

    // The third one changes a line that isn't in the code, and the last one adds a file beneath a file.
    fs::write(bad.join("finding.json"), good.to_string()).unwrap();
    for (patch, git) in [
        ("not a patch\n", "error: No valid patches in input"),
        (
            "--- a/missing.py\n+++ b/missing.py\n@@ -1 +1 @@\n-a\n+b\n",
            "error: missing.py: No such file or directory",
        ),
        (
            "--- a/README.md\n+++ b/README.md\n@@ -1 +1 @@\n-not in the file\n+b\n",
            "error: README.md: patch does not apply",
        ),
        (
            "--- /dev/null\n+++ b/src/embit/bip39.py/test.py\n@@ -0,0 +1 @@\n+a\n",
            "src/embit/bip39.py/test.py",
        ),
    ] {
        fs::write(bad.join("test.patch"), patch).unwrap();
        let (code, text) = swarm_review(&["check", image, path]);
        assert_eq!(code, Some(2));
        let end = "\nREFUSED: test.patch isn't a patch for this code\n";
        assert!(text.strip_suffix(end).unwrap().contains(git), "{text}");
    }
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
        &["reproduce", "image", "patch", "command", "failure", "more"],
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
    assert_eq!(
        swarm_review(&["check", "no-own-tests", "findings/embit-extra-space"]),
        (Some(2), text.into())
    );
}

/// The format check, the project's own tests and the finding's test.
/// They run in this order, and `check` stops at the first one that fails.
#[test]
fn steps_of_check() {
    let name = "embit-extra-space";
    let mut json = finding(name);
    build("steps:before", "embit", json["commit"].as_str().unwrap());
    extend("steps", "steps:before", r#"LABEL test="echo own tests""#);
    let folder = folder("steps");
    let folder = &folder.0;
    let patch = format!("findings/{name}/test.patch");
    fs::copy(&patch, folder.join("test.patch")).unwrap();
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
    assert!(text.starts_with(&format!("{own}{applied}")));
    assert!(text.ends_with("\nExit code: 1\nFAILS_AS_CLAIMED\n"));

    // The finding's test doesn't fail as claimed.
    for (command, end) in [
        ("true", "Exit code: 0\nDOESNT_FAIL\n"),
        ("exit 3", "Exit code: 3\nCOULDNT_RUN\n"),
    ] {
        json["command"] = json!(command);
        assert_eq!(check(&json), (Some(0), format!("{own}{applied}\n{end}")));
    }

    // A heading of ours isn't the test's output.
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

/// Docker stops in the middle of `check`. That says nothing about the finding.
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
        (" git apply -", off),
        ("rev-parse", gone),
        ("cat-file", gone),
    ] {
        let output = run(step, how, &["check", image, &path]);
        assert_eq!(String::from_utf8_lossy(&output.stderr), error, "{step}");
        assert_eq!(output.stdout, b"COULDNT_RUN\n", "{step}");
    }

    // The project's own tests run, and then Docker fails, before or during the finding's test.
    let third = "echo >>\"$0.labels\"; [ $(wc -l <\"$0.labels\") = 3 ] && chmod -x \"$0\"";
    for (step, how, error) in [
        ("log=", "echo off; exit 1", "off\n"),
        ("log=", "echo off; exit 125", "off\n"),
        ("log=", "echo off; kill -9 $$", "off\n"),
        // The labels are read three times, and the finding's test comes after the last one.
        ("inspect", third, gone.1.trim_end()),
    ] {
        let output = run(step, how, &["check", image, &path]);
        let text = String::from_utf8_lossy(&output.stdout);
        let end = format!("The finding's test\n{error}\nExit code: 125\nCOULDNT_RUN\n");
        assert!(text.ends_with(&end), "{how}\n{text}");
    }
}

#[test]
fn empty_settings_count_as_not_set() {
    let json = finding("embit-extra-space");
    let text = |field: &str| json[field].as_str().unwrap();
    build("empty-labels:before", "embit", text("commit"));
    extend(
        "empty-labels",
        "empty-labels:before",
        r#"LABEL test="" memory="""#,
    );
    let output = Command::new(env!("CARGO_BIN_EXE_swarm-review"))
        .env("TIMEOUT", "")
        .args(["reproduce", "empty-labels"])
        .arg("findings/embit-extra-space/test.patch")
        .args([text("command"), text("failure")])
        .output()
        .unwrap();
    assert!(output.stdout.ends_with(b"FAILS_AS_CLAIMED\n"));
}

/// Tests that give each answer, and tests that can't give one. The image has no label for the project's own tests.
#[test]
fn answers_of_reproduce() {
    let name = "embit-extra-space";
    let json = finding(name);
    let text = |field: &str| json[field].as_str().unwrap();
    let (test, failure) = (text("command"), text("failure"));
    build("answers:before", "embit", text("commit"));
    build(
        "answers:after",
        "embit",
        "9c305f1bb77491bd91f66f89cabe64f720b7ef45",
    );
    extend("answers-before", "answers:before", r#"LABEL test="""#);
    extend("answers-after", "answers:after", r#"LABEL test="""#);

    let folder = folder("answers");
    let work = &folder.0;
    fs::copy(format!("findings/{name}/test.patch"), work.join("test")).unwrap();
    fs::write(work.join("broken"), "not a patch\n").unwrap();
    // Git warns about the space at the end of the line.
    let warning = "--- /dev/null\n+++ b/note.py\n@@ -0,0 +1 @@\n+# A note \n";
    fs::write(work.join("warning"), warning).unwrap();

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
    let before = |expected: &str, command: &str| {
        try_it(expected, "answers-before", "test", command, failure)
    };

    before("FAILS_AS_CLAIMED", test);
    try_it("DOESNT_FAIL", "answers-after", "test", test, failure);
    try_it("COULDNT_RUN", "answers-before", "broken", test, failure);
    try_it(
        "COULDNT_RUN",
        "answers-before",
        "warning",
        "python missing.py",
        "adds whitespace errors",
    );
    before(
        "COULDNT_RUN",
        &format!("echo ')' >>tests/tests/test_extra_space.py; {test}"),
    );
    before("COULDNT_RUN", &format!("rm -r src/embit; {test}"));
    // With internet access, this one would pass.
    before(
        "COULDNT_RUN",
        "git ls-remote https://github.com/diybitcoinhardware/embit",
    );
    before("COULDNT_RUN", &format!("{test}; kill 1; sleep 9"));
    before(
        "FAILS_AS_CLAIMED",
        &format!("yes | head -c 1100000; {test}"),
    );
    before(
        "FAILS_AS_CLAIMED",
        &format!("for i in $(seq 400); do (true &); done; {test}"),
    );
    try_it(
        "FAILS_AS_CLAIMED",
        "answers-before",
        "test",
        "echo it broke; exit 1",
        "it broke\n",
    );
    // The second line alone is in the patch. That is fine, because the text is compared as a whole.
    let streams = "echo checking bip39; echo 'phrase = ' >&2; echo; echo >&2; exit 1";
    try_it(
        "FAILS_AS_CLAIMED",
        "answers-before",
        "test",
        streams,
        "checking bip39\nphrase = ",
    );

    // Freezes the timer and never ends.
    let output = Command::new(env!("CARGO_BIN_EXE_swarm-review"))
        .env("TIMEOUT", "5")
        .args([
            "reproduce",
            "answers-before",
            work.join("test").to_str().unwrap(),
        ])
        .args(["kill -STOP $PPID; while :; do :; done", failure])
        .output()
        .unwrap();
    assert!(output.stdout.ends_with(b"COULDNT_RUN\n"));
}

/// With stand-ins for `gh` and `curl`, so it needs no internet.
#[test]
fn reports_from_github() {
    let folder = folder("reports-from-github");
    let gh = "#!/bin/sh\nprintf '%s\\n' \"$@\" >\"$0.args\"\neval \"$GH\"\n";
    // The third picture is too big. If the download stops at the limit, `curl` is ended before it can say that it finished.
    let curl = r#"#!/bin/sh
PATH=$REAL_PATH
for address; do :; done
case $address in
*1) printf '\211PNG\r\n\032\n' ;;
*2) exit 22 ;;
*3) printf '\211PNG\r\n\032\n'; head -c 20000000 /dev/zero && : >"$0.finished" ;;
esac
"#;
    for (name, script) in [("gh", gh), ("curl", curl)] {
        let file = folder.0.join(name);
        fs::write(&file, script).unwrap();
        fs::set_permissions(&file, Permissions::from_mode(0o755)).unwrap();
    }
    let report = folder.0.join("report");
    let fetch = |how: &str, answer: &Value| {
        let output = Command::new(env!("CARGO_BIN_EXE_swarm-review"))
            .env("REAL_PATH", env::var("PATH").unwrap())
            .env("PATH", &folder.0)
            .env("GH", how)
            .env("ANSWER", answer.to_string())
            .args(["fetch", "owner/name", "12"])
            .arg(&report)
            .output()
            .unwrap();
        let [out, err] =
            [output.stdout, output.stderr].map(|text| String::from_utf8(text).unwrap());
        (output.status.code(), out, err)
    };
    let sends = "printf %s \"$ANSWER\"";
    let issue = |issue: Value| json!({"data": {"repository": {"issue": issue}}});

    let failed = fetch("echo 'gh: Not Found' >&2; exit 1", &json!(null));
    assert_eq!(failed.0, Some(2));
    assert_eq!(failed.2.trim_end(), "gh: Not Found");
    let (code, _, error) = fetch("echo Not JSON", &json!(null));
    assert_eq!(code, Some(2));
    assert_eq!(error, "expected value at line 1 column 1\n");
    for wrong in [
        json!(null),
        json!({"body": "Text"}),
        json!({"title": 1, "body": "Text"}),
        json!({"title": "Title"}),
        json!({"title": "Title", "body": 1}),
    ] {
        let (code, _, error) = fetch(sends, &issue(wrong.clone()));
        assert_eq!(code, Some(2), "{wrong}");
        assert_eq!(error, "GitHub sent no title or no text\n", "{wrong}");
    }
    assert!(!report.exists());

    let [a, b, c] = [1, 2, 3].map(|number| {
        format!("https://github.com/user-attachments/assets/00000000-0000-0000-0000-{number:012}")
    });
    let good = issue(json!({"title": "Title", "body": format!("Text\n![]({a})\n{b}\n{c}")}));
    let (code, out, _) = fetch(sends, &good);
    assert_eq!((code, out.as_str()), (Some(0), "SAVED\n"));
    let text = fs::read_to_string(report.join("report.md")).unwrap();
    assert_eq!(
        text,
        format!(
            "# Title\n\nText\n![](picture-1.png)\n{b} [not saved: it didn't load]\n\
            {c} [not saved: it is bigger than 10 MB]\n"
        )
    );
    assert!(!folder.0.join("curl.finished").exists());
    let picture = fs::read(report.join("picture-1.png")).unwrap();
    assert_eq!(picture, b"\x89PNG\r\n\x1a\n");
    let asked = fs::read_to_string(folder.0.join("gh.args")).unwrap();
    assert!(
        asked.ends_with("-f\nowner=owner\n-f\nname=name\n-F\nnumber=12\n"),
        "{asked}"
    );

    // The folder is there now.
    let (code, _, error) = fetch(sends, &good);
    assert_eq!(code, Some(2));
    let start = format!("REFUSED: {}: ", report.display());
    assert!(error.starts_with(&start), "{error}");
    assert_eq!(fs::read_to_string(report.join("report.md")).unwrap(), text);

    fs::remove_file(folder.0.join("gh")).unwrap();
    let (code, _, error) = fetch(sends, &good);
    assert_eq!(code, Some(2));
    assert!(error.starts_with("gh: No such file"), "{error}");
}
