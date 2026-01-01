use std::process::Command;
use std::path::PathBuf;

#[cfg(target_os = "macos")]
fn library_flags() {
    // /opt/homebrew/Cellar/gcc/15.2.0/lib/gcc/current
    let gfortran_lib_path = find_gfortran_gfortran_library_path();

    let gfortran_lib_arg = gfortran_lib_path
        .to_str()
        .ok_or("utf8")
        .expect("Failed to convert path to utf8 string");

    println!("cargo:rustc-link-arg=-Wl,-L,{}", gfortran_lib_arg);
}

#[cfg(not(target_os = "macos"))]
fn library_flags() {}

pub enum GfortranCommand {
    PrintFileName {
        file_name: String,
    }
}

impl GfortranCommand {
    pub fn to_command(&self) -> Command {
        let mut command = Command::new("gfortran");
        match self {
            GfortranCommand::PrintFileName { file_name } => {
                command.arg(format!("-print-file-name={}", file_name));
            }
        }
        command
    }

    pub fn run(&self) -> String {
        let output = self.to_command().output().expect("Failed to execute gfortran command");
        String::from_utf8(output.stdout)
            .expect("Path contains non-utf8 characters")
            .trim()
            .to_string()
    }
}

pub fn find_gfortran_library_path(library_name: &str) -> PathBuf {
    let cmd = GfortranCommand::PrintFileName {
        file_name: library_name.to_string(),
    };

    let result_str = cmd.run();

    if result_str.is_empty() {
        panic!("gfortran did not return a path for library {}", library_name);
    }

    let path = PathBuf::from(result_str);

    let dir_path = path.parent()
        .unwrap_or_else(|| panic!("Failed to get parent directory of {:?}", path))
        .to_owned();

    dir_path
}

pub fn find_gfortran_gfortran_library_path() -> PathBuf {
    find_gfortran_library_path("libgfortran.a")
}

pub fn main() {
    library_flags();

    fortranc::Build::new()
        .file("src/hello.f90")
        .compile("hello");

    println!("cargo:rustc-link-lib=gfortran");
}