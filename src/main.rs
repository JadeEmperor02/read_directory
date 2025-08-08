use std::{ ffi::{ OsString }, fs };

fn main() -> std::io::Result<()> {
    let paths = fs::read_dir("../")?;
    for path in paths {
        match path {
            Ok(entry) => {
                let os_string: OsString = entry.file_name();
                match os_string.into_string() {
                    Ok(string) => println!("found a file: {}", string),
                    Err(os_string) => println!("found a non-UTF-8 filename: {:?}", os_string),
                }
            }
            Err(_) => println!("couldnt read the path provided"),
        }
    }
    Ok(())
}
