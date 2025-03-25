use opml::OPML;
use std::fs::File;
use std::io::Read;

fn print_outlines(outlines: &[opml::Outline]) {
    for outline in outlines {
        if let Some(xml_url) = &outline.xml_url {
            println!("RSS Feed: {} - {}", outline.text, xml_url);
        }
        if !outline.outlines.is_empty() {
            print_outlines(&outline.outlines);
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // read the OPML file
    let mut file = File::open("feeds.opml")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    // parse the OPML file
    let opml = OPML::from_str(&contents)?;

    // print basic information about the OPML file
    println!("OPML Title: {}", opml.head.unwrap().title.unwrap());

    // recursively extract RSS feed links
    print_outlines(&opml.body.outlines);

    Ok(())
}
