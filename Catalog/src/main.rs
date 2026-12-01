mod content;

use content::media::Media;
use content::catalog::Catalog;

fn main() {
    let audiobook = Media::Audiobook{title : String::from("An Audiobook")};
    let good_movie = Media::Movie{title : String::from("GoodMovie"), director : String::from("GoodMovie")};
    let bad_book = Media::Book{title : String::from("BadBook"), author: String::from("BadBook")};
    let podcast = Media::Podcast(10);
    let placeholder = Media::Placeholder;
    let mut catalog = Catalog::new();

    catalog.add(audiobook);
    catalog.add(good_movie);
    catalog.add(bad_book);
    catalog.add(podcast);
    catalog.add(placeholder);

    let item = catalog.get_by_index(40);
    let placeholder = Media::Placeholder;

    // println!("{:#?}", item.unwrap());
    // println!("{:#?}", item.expect("expect media"));

    println!("{:#?}", item.unwrap_or(&placeholder));
    // println!("{}",audiobook.description());
    // println!("{}",good_movie.description());
    // println!("{}",bad_book.description());

    // println!("{:#?}",catalog);

    // match catalog.items.get(10) {
    //     Some(value) => {
    //         println!("{:#?}", value);
    //     }
    //     None => {
    //         println!("Nothing Found");
    //     }
    // }

    // match catalog.get_by_index(0){
    //     MightHaveAValue::ThereIsAValue(value) => {
    //         println!("{:#?}", value);
    //     }
    //     MightHaveAValue::NoValueAvailable => {
    //         println!("NoValueAvailable");
    //     }
    // }

    // if let Some(value) = catalog.get_by_index(9990) {
    //     println!("Item in pattern match : {:#?}", value)
    // } else {
    //     println!("No Item in pattern match")
    // }

    // match catalog.get_by_index(0){
    //     Some(value) => {
    //         println!("{:#?}", value);
    //     }
    //     None => {
    //         println!("NoValueAvailable");
    //     }
    // }
}



