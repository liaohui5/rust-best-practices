use movie_dvd_importer::read_file_to_json;
use rfd::FileDialog;
use std::error;
use std::path::PathBuf;
use std::process;

// 读取文件并另存为 json 格式数据的文件
fn run(file_path: PathBuf) -> Result<(), Box<dyn error::Error>> {
    println!("You selected: {:?}", file_path);
    let json_file_path = read_file_to_json(file_path)?;
    println!("Saved to: {:?}", json_file_path);
    Ok(())
}

fn main() -> Result<(), Box<dyn error::Error>> {
    // 打开系统文件选择框,  选择 DVDs.txt 文件
    let file = FileDialog::new()
        .add_filter("text", &["txt"])
        .set_title("Please select a DVD text file")
        .set_directory("/Users/secret/Downloads")
        .pick_file();

    match file {
        None => {
            println!("No file selected");
            process::exit(1);
        },
        Some(file_path) => run(file_path)?,
    }

    Ok(())
}
