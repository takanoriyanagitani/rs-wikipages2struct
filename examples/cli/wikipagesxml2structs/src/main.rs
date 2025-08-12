use std::io;

use io::Read;

use std::process::ExitCode;

use rs_wikipages2struct::Page;
use rs_wikipages2struct::xmlpages2pages;

fn page2print(p: &Page) -> Result<(), io::Error> {
    let jpage: String = serde_json::to_string(p)?;
    println!("{jpage}");
    Ok(())
}

fn xpstr2pages(xs: String) -> Result<Vec<Page>, io::Error> {
    xmlpages2pages(xs.as_str())
}

fn stdin2string(limit: u64) -> Result<String, io::Error> {
    let stdin = io::stdin();
    let handle = stdin.lock();
    let mut buf = String::new();

    // `take(limit)` returns a `Take` reader that will stop after `limit` bytes.
    handle.take(limit).read_to_string(&mut buf)?;
    Ok(buf)
}

fn sub() -> Result<(), io::Error> {
    let xml = stdin2string(u64::MAX)?;
    let pages = xpstr2pages(xml)?;
    for page in pages {
        page2print(&page)?;
    }
    Ok(())
}

fn main() -> ExitCode {
    match sub() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
