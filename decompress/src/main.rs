use std::fs;
use std::io;

fn main() {
    // the real logic of the program resides in real_main function
    // for clean end and exit we use this steps
    std::process::exit(real_main());
}

fn real_main() -> i32 {
    let args: Vec<_> = std::env::args().collect(); // collect users input in the cli

    if args.len() < 2 {
        println!("Usage: {} <filename>", args[0]);
        return 1;
    }

    let fname = std::path::Path::new(&*args[1]);
    let file = fs::File::open(&fname).unwrap();

    // using the archive reader function
    let mut archive = zip::ZipArchive::new(file).unwrap();

    // covering the entierlength of zip archive as there might be multiple files
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).unwrap();

        // enclosed_name() ensures the file path is safe to use as a Path
        let outpath = match file.enclosed_name() {
            Some(path) => path.to_owned(), // Cloning the path
            None => continue,
        };
        {
            let comment = file.comment();
            if !comment.is_empty() {
                println!("File {} comment: {}", i, comment);
            }
        }

        // the zip can contain other folders too
        if (*file.name()).ends_with('/') {
            println!("File {} extracted to \"{}\" ", i, outpath.display());
            // create_dir_all recursively creates a new directory
            fs::create_dir_all(&outpath).unwrap();
        } else {
            println!(
                "File {} extracted to \"{}\" ({} bytes)",
                i,
                outpath.display(),
                file.size()
            );

            // if there is no parent for those files, create a new directory
            if let Some(p) = outpath.parent() {
                if !p.exists() {
                    fs::create_dir_all(&p).unwrap();
                }
            }
            let mut outfile = fs::File::create(&outpath).unwrap();
            io::copy(&mut file, &mut outfile).unwrap();
        }

        // Get and Set permissions for the extracted files
        #[cfg(unix)]
        {
            use std::os::unix::fs::PremissionExt;

            if let Some(mode) = file.unix_mode() {
                fs::set_permissions(&outpath, fs::Permissions::from_mode(mode)).unwrap();
            }
        }
    }

    0
}
