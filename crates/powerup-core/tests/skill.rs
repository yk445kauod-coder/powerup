#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::fs;

use powerup_core::{Error, LoadedPowerup, PowerupKind, export_skill, import_skill};
use tempfile::tempdir;

use common::{HELLO_DOC, HELLO_YAML, write_files};

fn write_skill(root: &std::path::Path, name: &str) -> std::path::PathBuf {
    let skill = root.join("source");
    fs::create_dir_all(skill.join("scripts")).unwrap();
    fs::write(
        skill.join("SKILL.md"),
        format!(
            "---\nname: {name}\ndescription: Use when reviewing a pull request\nlicense: MIT\nmetadata:\n  version: \"1.2.0\"\n  author: Example\n  tags: review, git\n---\n# {name}\n\nRead the diff and report concrete issues.\n"
        ),
    )
    .unwrap();
    fs::write(skill.join("scripts").join("check.sh"), "echo ok\n").unwrap();
    skill
}

#[test]
fn imports_a_skill_directory_as_a_skill_powerup() {
    let temp = tempdir().unwrap();
    let source = write_skill(temp.path(), "code-review");
    let target = temp.path().join("powerups").join("code-review");

    let imported = import_skill(&source, &target, false).unwrap();
    assert_eq!(imported.name, "code-review");
    assert_eq!(imported.root, target);

    let powerup = LoadedPowerup::load(&target).unwrap();
    assert_eq!(powerup.name(), "code-review");
    assert_eq!(powerup.manifest().kind, PowerupKind::Skill);
    assert!(!powerup.manifest().is_executable());
    assert_eq!(powerup.manifest().author, "Example");
    assert_eq!(powerup.tags(), ["review", "git"]);
    assert!(powerup.doc().starts_with("---\nname: code-review"));
    assert!(target.join("scripts/check.sh").is_file());
}

#[test]
fn imports_a_single_skill_file() {
    let temp = tempdir().unwrap();
    let source = temp.path().join("SKILL.md");
    fs::write(
        &source,
        "---\nname: writing-review\ndescription: Tighten a draft\n---\n# writing-review\n\nCut filler.\n",
    )
    .unwrap();
    let target = temp.path().join("writing-review");

    import_skill(&source, &target, false).unwrap();
    let powerup = LoadedPowerup::load(&target).unwrap();
    assert_eq!(powerup.name(), "writing-review");
    assert!(!target.join("scripts").exists());
}

#[test]
fn rejects_a_skill_without_frontmatter() {
    let temp = tempdir().unwrap();
    let source = temp.path().join("SKILL.md");
    fs::write(&source, "# no metadata\n").unwrap();
    let target = temp.path().join("target");

    let error = import_skill(&source, &target, false).unwrap_err();
    assert!(
        matches!(error, Error::SkillFrontmatterMissing { .. }),
        "{error}"
    );
    assert!(!target.exists());
}

#[test]
fn refuses_to_overwrite_an_existing_target_without_force() {
    let temp = tempdir().unwrap();
    let source = write_skill(temp.path(), "code-review");
    let target = temp.path().join("code-review");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("keep.txt"), "keep").unwrap();

    let error = import_skill(&source, &target, false).unwrap_err();
    assert!(matches!(error, Error::SkillTargetExists { .. }), "{error}");
    assert!(target.join("keep.txt").is_file());

    import_skill(&source, &target, true).unwrap();
    assert!(!target.join("keep.txt").exists());
    assert!(target.join("POWERUP.md").is_file());
}

#[test]
fn exports_a_powerup_as_a_skill_with_generated_frontmatter() {
    let temp = tempdir().unwrap();
    let source = temp.path().join("source");
    let root = write_files(&source, HELLO_YAML, HELLO_DOC);
    fs::create_dir(root.join("scripts")).unwrap();
    fs::write(root.join("scripts").join("hello.sh"), "echo hi\n").unwrap();
    let powerup = LoadedPowerup::load(&root).unwrap();
    let target = temp.path().join("hello-skill");

    let exported = export_skill(&powerup, &target, false).unwrap();
    assert_eq!(exported.skill_path, target.join("SKILL.md"));

    let skill = fs::read_to_string(target.join("SKILL.md")).unwrap();
    assert!(skill.starts_with("---\nname: hello-powerup\n"));
    assert!(skill.contains("description: Says hello"));
    assert!(skill.contains("version: 0.1.0"));
    assert!(skill.contains("# hello-powerup"));
    assert!(target.join("scripts/hello.sh").is_file());
}

#[test]
fn exports_existing_frontmatter_verbatim() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("skill");
    let doc = "---\nname: writing-review\ndescription: Tighten a draft\n---\n# writing-review\n\nCut filler.\n";
    fs::create_dir(&root).unwrap();
    fs::write(
        root.join("powerup.yaml"),
        "name: writing-review\nversion: 0.1.0\ndescription: Tighten a draft\nkind: skill\n",
    )
    .unwrap();
    fs::write(root.join("POWERUP.md"), doc).unwrap();
    let powerup = LoadedPowerup::load(&root).unwrap();
    let target = temp.path().join("exported");

    export_skill(&powerup, &target, false).unwrap();
    assert_eq!(fs::read_to_string(target.join("SKILL.md")).unwrap(), doc);
}

#[test]
fn refuses_to_import_into_the_source_directory() {
    let temp = tempdir().unwrap();
    let source = write_skill(temp.path(), "code-review");

    let error = import_skill(&source, &source, true).unwrap_err();
    assert!(
        matches!(error, Error::SkillTargetInsideSource { .. }),
        "{error}"
    );
    assert!(source.join("SKILL.md").is_file());
}

#[test]
fn refuses_to_export_into_the_source_directory() {
    let temp = tempdir().unwrap();
    let root = write_files(temp.path(), HELLO_YAML, HELLO_DOC);
    let powerup = LoadedPowerup::load(&root).unwrap();

    let error = export_skill(&powerup, &root, true).unwrap_err();
    assert!(
        matches!(error, Error::SkillTargetInsideSource { .. }),
        "{error}"
    );
}

#[test]
fn exports_internal_skill_tools() {
    let temp = tempdir().unwrap();
    let root = temp.path().join("toolbox");
    fs::create_dir_all(root.join("tools").join("lookup")).unwrap();
    fs::write(
        root.join("powerup.yaml"),
        "name: toolbox\nversion: 0.1.0\ndescription: A toolbox\nkind: skill\n",
    )
    .unwrap();
    fs::write(root.join("POWERUP.md"), "# toolbox\n\nUse the tools.\n").unwrap();
    fs::write(
        root.join("tools/lookup/powerup.yaml"),
        "name: lookup\nversion: 0.1.0\ndescription: Look up\nrun:\n  command: echo hi\n",
    )
    .unwrap();
    fs::write(root.join("tools/lookup/POWERUP.md"), "# lookup\n").unwrap();

    let powerup = LoadedPowerup::load(&root).unwrap();
    let target = temp.path().join("exported");
    export_skill(&powerup, &target, false).unwrap();
    assert!(target.join("tools/lookup/powerup.yaml").is_file());
    assert!(target.join("tools/lookup/POWERUP.md").is_file());
}
