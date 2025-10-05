use std::{
    fs::{File, ReadDir, read_dir},
    io::{self, BufRead, BufReader},
    path::{Path, PathBuf},
};

const ALLOWED_EXTENSIONS: &[&str] = &[
    "txt", "json", "csv", "tsv", "xml", "html", "htm", "css", "js", "ts", "md", "toml", "yaml",
    "yml", "ini", "log", "rs", "py", "java", "c", "cpp", "pdf", "tsx"
];

fn main() {
    let mut files = Vec::new();

    match read_dir("./files") {
        Ok(base_dir) => {
            store_files(base_dir, &mut files, ALLOWED_EXTENSIONS);
            loop {
                println!("Choose an option:");
                println!("1. List files");
                println!("2. Count words");
                let num: String = input();
                match num.trim() {
                    "1" => list_files(&files),
                    "2" => cout_words(&files),
                    "q" => {
                        println!("Exiting...");
                        break;
                    }
                    _ => println!("Invalid option"),
                }
            }
        }
        Err(e) => eprintln!("Upload files in ./files dir"),
    }
}

// input form user
fn input() -> String {
    let mut num = String::new();
    io::stdin()
        .read_line(&mut num)
        .expect(" failed to get input");
    return num;
}

// in-memory file storage process
fn store_files(dir: ReadDir, files: &mut Vec<PathBuf>, allowed_ext: &[&str]) {
    for entry in dir {
        match entry {
            Ok(entry) => {
                let path = entry.path();
                if path.is_file() {
                    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                        if allowed_ext.contains(&ext) {
                            println!("✅ Added: {}", path.display());
                            files.push(path);
                        } else {
                            println!("⏭️  Skipped (unsupported type): {}", path.display());
                        }
                    }
                }
            }
            Err(e) => eprintln!("⚠️  Error reading entry: {}", e),
        }
    }
}

// list the file in the tree
fn list_files(files: &[PathBuf]) {
    if files.is_empty() {
        println!("\n📁 No files found! Please add text-based files to the directory.");
    } else {
        println!("\n📁 Found {} file(s):", files.len());
        for (i, path) in files.iter().enumerate() {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy())
                .unwrap_or_else(|| path.to_string_lossy());
            println!("  {}. {}", i + 1, name);
        }
    }
}

// list the files and allows to select the file
fn cout_words(files: &[PathBuf]) {
    list_files(files);
    let num: String = input();
    let index: usize = num.trim().parse().expect("Invalid number");
    count_words_of_file(&files[index - 1]);
}

// counts the word for a specific file
fn count_words_of_file(file_path: &PathBuf) {
    let path = Path::new(file_path);
    let file = File::open(&path).expect("unable to open file");
    let buffer = BufReader::new(file);
    let mut total_words = 0;
    for line in buffer.lines() {
        let line = line.expect("Failed to read line");
        total_words += line.split_whitespace().count();
    }
    println!("Total word count: {}", total_words);
}
