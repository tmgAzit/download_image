use std::error::Error;
use std::fs::File;
use std::io::copy;
use tempfile::Builder;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let tmp_dir = Builder::new().prefix("example").tempdir()?;
    let target = "https://www.rust-lang.org/logos/rust-logo-512x512.png";
    // creating client for the request
    let client = reqwest::Client::new();

    let response = client.get(target).send().await?;
    // println!("Response: {response:#?}");

    let mut file = {
        // get the filename from the url
        let fname = response
            .url()
            .path_segments()
            .and_then(|segments| segments.last())
            .and_then(|name| if name.is_empty() { None } else { Some(name) })
            .unwrap_or("tmp.bin");
        println!("File to download: '{}'", fname);
        // define the file path that we want to create in tempdir with the filename
        let file_path = tmp_dir.path().join(fname);
        println!("The file is located: {:?}", file_path);
        // create file in that directory under the given filename
        File::create(file_path)?
    };
    println!("\nSize of the file, initial: {}", file.metadata()?.len());
    println!("{file:?}");

    // get the image/content
    let image = response.bytes().await?;

    // copy that image/content to the created file in the specified path
    copy(&mut image.as_ref(), &mut file)?;
    println!("\nSize of the file, final: {}", file.metadata()?.len());
    println!("{file:?}");
    Ok(())
}
