#[derive(Debug)]
enum Media {
    Book {title : String, author : String},
    Movie{title : String, director : String},
    Audiobook {title : String}
}

impl Media {
    fn description(&self) -> String {
        // if let Media::Book { title, author } = self {
        //     format!("Book : {} Author : {}", title, author)
        // } else if let Media::Movie { title, director } = self {
        //     format!("Movie: {} Director : {}", title, director)
        // } else if let Media::Audiobook { title } = self {
        //     format!("Audiobook: title: {}", title)
        // }
        // else {
        //     String::from("Media Description")
        // }

        match self {
            Media::Book {title, author} => {
                format!("Book : {} Author : {}", title, author)
            }
            Media::Movie {title, director} => {
                format!("Movie : {} Director : {}", title, director)
            }
            Media::Audiobook {title} => {
                format!("Audiobook : {}", title)
             }
        }
    }
}
#[derive(Debug)]
struct Catalog {
    items : Vec<Media>,
}

impl Catalog {
    fn new() -> Catalog {
        Catalog { items : Vec::new() }
    }

    fn add(&mut self, media : Media) {
        self.items.push(media)
    }
}

fn print_media(media: Media) {
    println!("{:#?}", media);
}

fn main() {
    let audiobook = Media::Audiobook{title : String::from("An Audiobook")};
    let good_movie = Media::Movie{title : String::from("GoodMovie"), director : String::from("GoodMovie")};
    let bad_book = Media::Book{title : String::from("BadBook"), author: String::from("BadBook")};

    let mut catalog = Catalog::new();

    catalog.add(audiobook);
    catalog.add(good_movie);
    catalog.add(bad_book);

    // println!("{}",audiobook.description());
    // println!("{}",good_movie.description());
    // println!("{}",bad_book.description());

    println!("{:#?}",catalog);
}
