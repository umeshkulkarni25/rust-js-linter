use std::{
    ffi::OsStr,
    fs::{self},
    io::Error,
    path::{Path, PathBuf},
};

const EXPECTED_EXTENSIONS: [&str; 3] = ["js", "mjs", "cjs"];
const EXCLUSION_DIR_LIST: [&str; 4] = ["node_modules", ".git", "build", "dist"];

pub fn read_file(file_path: &Path) -> Result<String, Error> {
    fs::read_to_string(file_path)
}

fn is_valid_file(file_path: &Path) -> bool {
    EXPECTED_EXTENSIONS
        .iter()
        .any(|&ext| Some(OsStr::new(ext)) == file_path.extension())
}

#[derive(Debug)]
pub struct ExtractionError {
    pub path: PathBuf,
    pub error: Error,
}

#[derive(Debug)]
pub struct FileExtractionReport {
    pub valid_files: Vec<PathBuf>,
    pub failures: Vec<ExtractionError>,
}

pub fn find_files(root: &Path) -> FileExtractionReport {
    let mut dirs_to_search = vec![root.to_path_buf()];
    let mut valid_files: Vec<PathBuf> = vec![];
    let mut failures: Vec<ExtractionError> = vec![];

    if root.is_file() {
        if is_valid_file(root) {
            valid_files.push(root.to_path_buf());
        }
        return FileExtractionReport {
            valid_files,
            failures,
        };
    }

    while let Some(dir) = dirs_to_search.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(err) => {
                failures.push(ExtractionError {
                    path: dir,
                    error: err,
                });
                continue;
            }
        };
        for entry in entries {
            let entry = match entry {
                Ok(e) => e,
                Err(err) => {
                    failures.push(ExtractionError {
                        path: dir.clone(),
                        error: err,
                    });
                    continue;
                }
            };
            let file_type = match entry.file_type() {
                Ok(e) => e,
                Err(err) => {
                    failures.push(ExtractionError {
                        path: entry.path(),
                        error: err,
                    });
                    continue;
                }
            };
            let file_path = entry.path();

            if file_type.is_dir() {
                let dir_name = entry.file_name();
                let should_exclude = EXCLUSION_DIR_LIST
                    .iter()
                    .any(|&dir_to_exclude| dir_to_exclude == dir_name);
                if should_exclude {
                    continue;
                }

                dirs_to_search.push(file_path);
            } else if file_type.is_file() && is_valid_file(&file_path) {
                valid_files.push(file_path);
            }
        }
    }

    FileExtractionReport {
        valid_files,
        failures,
    }
}

#[cfg(test)]
mod tests {

    use std::io::ErrorKind;

    use super::*;
    use tempfile::tempdir;

    #[test]
    fn returns_file_content() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("sample.txt");

        let write_content = "hello world!";
        fs::write(&path, write_content).unwrap();

        let read_content = read_file(&path).unwrap();
        assert_eq!(read_content, write_content);
    }

    #[test]
    fn missing_file_returns_not_found() {
        let dir = tempdir().unwrap();
        let path: PathBuf = dir.path().join("random_path");

        let err = read_file(&path).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::NotFound);
    }

    #[test]
    fn finds_single_files_in_provided_dir() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("sample.js");

        fs::write(&path, "console.log('hello world!')").unwrap();

        let report = find_files(dir.path());
        assert_eq!(report.valid_files, vec![path])
    }

    #[test]
    fn finds_only_js_files() {
        let dir = tempdir().unwrap();

        let js_path = dir.path().join("sample.js");
        let js_content = "console.log('hello world!')";
        fs::write(&js_path, js_content).unwrap();

        let css_path = dir.path().join("decorate.css");
        let css_content = "//i am a css file";
        fs::write(&css_path, css_content).unwrap();

        let report = find_files(dir.path());
        assert_eq!(report.valid_files, vec![js_path])
    }

    #[test]
    fn finds_js_cjs_mjs_files() {
        let dir = tempdir().unwrap();

        let js_path = dir.path().join("sample.js");
        fs::write(&js_path, "js_content").unwrap();

        let cjs_path = dir.path().join("test1.cjs");
        fs::write(&cjs_path, "cjs_content").unwrap();

        let mjs_path = dir.path().join("test2.mjs");
        fs::write(&mjs_path, "mjs_content").unwrap();

        let css_path = dir.path().join("decorate.css");
        fs::write(&css_path, "css_content").unwrap();

        let mut expected_files = vec![js_path, cjs_path, mjs_path];
        expected_files.sort();

        let mut report = find_files(dir.path());
        report.valid_files.sort();

        assert_eq!(report.valid_files, expected_files);
    }

    #[test]
    fn does_not_panic_on_no_extension_files() {
        let dir = tempdir().unwrap();

        let js_path = dir.path().join("sample.js");
        fs::write(&js_path, "js_content").unwrap();

        let no_ext_path = dir.path().join(".gitignore");
        fs::write(&no_ext_path, "nb_ext_content").unwrap();

        let report = find_files(dir.path());
        assert_eq!(report.valid_files, vec![js_path]);
    }

    #[test]
    fn fetches_nested_files_from_subfolders() {
        let dir = tempdir().unwrap();

        let js_path = dir.path().join("sample.js");
        fs::write(&js_path, "js_content").unwrap();

        let sub_dir_path = dir.path().join("sub-dir");
        fs::create_dir(&sub_dir_path).unwrap();

        let nested_js_path = sub_dir_path.join("nested-sample.js");
        fs::write(&nested_js_path, "nested_js_content").unwrap();

        let mut expected_files = vec![js_path, nested_js_path];
        expected_files.sort();

        let mut report = find_files(dir.path());
        report.valid_files.sort();

        assert_eq!(report.valid_files, expected_files);
    }

    #[test]
    fn ignores_dirs_from_exclusion_list() {
        let dir = tempdir().unwrap();

        let js_path = dir.path().join("sample.js");
        fs::write(&js_path, "js_content").unwrap();

        let node_modules_path = dir.path().join("node_modules");
        fs::create_dir(&node_modules_path).unwrap();

        let node_modules_file_path = node_modules_path.join("node-module-sample.js");
        fs::write(&node_modules_file_path, "node_module_sample_content").unwrap();

        let dot_git_path = dir.path().join(".git");
        fs::create_dir(&dot_git_path).unwrap();

        let dot_git_file_path = dot_git_path.join("git-sample.js");
        fs::write(&dot_git_file_path, "git_sample_content").unwrap();

        let dist_path = dir.path().join("dist");
        fs::create_dir(&dist_path).unwrap();

        let dist_file_path = dist_path.join("dist-sample.js");
        fs::write(&dist_file_path, "dist_content").unwrap();

        let build_path = dir.path().join("build");
        fs::create_dir(&build_path).unwrap();

        let build_file_path = build_path.join("build-sample.js");
        fs::write(&build_file_path, "build_sample_content").unwrap();

        let expected_files = vec![js_path];
        let report = find_files(dir.path());

        assert_eq!(report.valid_files, expected_files);
    }

    #[test]
    #[cfg(unix)]
    fn doesnt_follow_symlink() {
        let dir = tempdir().unwrap();

        let js_path = dir.path().join("sample.js");
        fs::write(&js_path, "js_content").unwrap();

        let sub_dir_path = dir.path().join("sub-dir");
        fs::create_dir(&sub_dir_path).unwrap();

        std::os::unix::fs::symlink(js_path, sub_dir_path.join("symlink.js")).unwrap();

        let report = find_files(sub_dir_path.as_path());
        assert_eq!(report.valid_files, vec![] as Vec<PathBuf>);
    }

    #[test]
    fn works_with_single_file_as_starting_point() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("sample.js");
        fs::write(&path, "console.log('hello world!')").unwrap();

        let report = find_files(&path.to_path_buf());
        assert_eq!(report.valid_files, vec![path])
    }

    #[test]
    fn rejects_non_js_file_as_starting_point() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("sample.css");
        fs::write(&path, "").unwrap();

        let report = find_files(&path.to_path_buf());
        assert_eq!(report.valid_files, vec![] as Vec<PathBuf>)
    }
    #[test]
    #[cfg(unix)]
    fn continues_past_unreadable_folder() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("sample.js");
        fs::write(&path, "").unwrap();

        let sub_dir_path = dir.path().join("sub-dir");
        fs::create_dir(&sub_dir_path).unwrap();

        let nested_js_path = sub_dir_path.join("nested-sample.js");
        fs::write(&nested_js_path, "nested_js_content").unwrap();

        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&sub_dir_path, fs::Permissions::from_mode(0o000)).unwrap();

        let report = find_files(dir.path());
        assert_eq!(report.valid_files, vec![path]);

        assert_eq!(report.failures.len(), 1);
        assert_eq!(report.failures[0].error.kind(), ErrorKind::PermissionDenied);

        fs::set_permissions(&sub_dir_path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn reports_missing_root_as_failure() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("non-existent");
        let result = find_files(path.as_path());
        assert!(result.valid_files.is_empty());
        assert_eq!(result.failures.len(), 1);
        assert_eq!(result.failures[0].error.kind(), ErrorKind::NotFound);
    }
}
