//! `flelink run ./model.gguf`: a model file on this machine becomes a recipe; its parts and a vision encoder next to it are
//! linked into the models folder, nothing is copied or moved.
mod common;
use flelink_core::recipe;

#[test]
fn a_gguf_file_becomes_a_recipe_with_its_mmproj() {
    let t = common::tmp("local-gguf");
    let elsewhere = t.join("Downloads");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let file = elsewhere.join("My Model-Q4_K_M.gguf");
    common::write(
        &file,
        &common::kv("llama", "My Model 1B", false),
        &common::tensors(false),
    );
    let mm = elsewhere.join("mmproj-my-model-f16.gguf");
    common::write(
        &mm,
        &common::kv("clip", "mmproj", false),
        &common::tensors(false),
    );
    let home = t.join("data");

    let what = file.to_string_lossy().to_string();
    assert!(recipe::is_gguf_path(&what));
    let r = recipe::find_typed(&home, &what).unwrap();
    assert_eq!(r.id, "local-My-Model-Q4_K_M");
    assert_eq!(r.title, "My Model 1B");
    assert_eq!(r.model.repo, "local/My-Model-Q4_K_M");
    assert_eq!(r.model.files, ["My Model-Q4_K_M.gguf"]);
    assert_eq!(r.model.size, std::fs::metadata(&file).unwrap().len());
    assert_eq!(r.mmproj.as_ref().unwrap().file, "mmproj-my-model-f16.gguf");
    assert_eq!(r.run.args, ["-mm", "{mmproj}"]);
    // linked, not copied: the original stays where it is
    let linked = r.file_path(&home, &r.model.files[0]);
    // a symbolic link on Unix; on Windows a hard link, which has a path of its own but the same contents
    #[cfg(unix)]
    assert_eq!(
        std::fs::canonicalize(&linked).unwrap(),
        std::fs::canonicalize(&file).unwrap()
    );
    assert_eq!(
        std::fs::read(&linked).unwrap(),
        std::fs::read(&file).unwrap()
    );
    assert!(file.exists());
    // a second start finds the link it made and keeps it
    recipe::find_typed(&home, &what).unwrap();

    // a recipe id is never read as a folder, a folder written as a path is
    assert!(!recipe::is_gguf_path("llama-3.2-1b"));
    assert!(recipe::is_gguf_path(&format!("{}/", elsewhere.display())));
}

#[test]
fn a_split_model_with_a_missing_part_says_which() {
    let t = common::tmp("local-gguf-split");
    let first = t.join("big-00001-of-00002.gguf");
    common::write(
        &first,
        &common::kv("llama", "Big", false),
        &common::tensors(false),
    );
    let err = recipe::find_typed(&t.join("data"), &first.to_string_lossy()).unwrap_err();
    assert!(
        format!("{err:#}").contains("big-00002-of-00002.gguf"),
        "{err:#}"
    );
}
