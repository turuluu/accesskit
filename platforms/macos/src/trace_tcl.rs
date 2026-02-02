#[macro_export]
macro_rules! abs_file_loc {
    () => {{
        use std::path::PathBuf;

        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let file_path = file!();

        let mut workspace_root = manifest_dir.clone();
        while !workspace_root.join(file_path).exists() && workspace_root.pop() {}

        let abs_path = workspace_root.join(file_path);

        format!(
            "{}:{}",
            abs_path.canonicalize().unwrap_or(abs_path).display(),
            line!()
        )
    }};
}

#[macro_export]
macro_rules! print_tcl {
    () => {{
        println!(
            "T[ {:?} ]\tC[ {} ]\tL[ {} ]",
            std::thread::current().id(),
            module_path!(),
            $crate::abs_file_loc!()
        );
        use std::io::Write;
        std::io::stdout().flush().ok();
    }};
    ($($arg:tt)*) => {{
        print!(
            "T[ {:?} ]\tC[ {} ]\tL[ {} ]",
            std::thread::current().id(),
            module_path!(),
            $crate::abs_file_loc!()
        );
        println!($($arg)*);
        use std::io::Write;
        std::io::stdout().flush().ok();
    }};
}