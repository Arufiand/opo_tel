#[derive(Debug)]
pub enum Media {
    Book {title : String, author : String},
    Movie{title : String, director : String},
    Audiobook {title : String},
    Placeholder,
    Podcast (u32)
}

impl Media {
     pub fn description(&self) -> String {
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
            Media::Podcast(id) => {
                format!("Podcast : {}", id)
            }
            Media::Placeholder => {
                "Placeholder".to_string()
            }
        }
    }
}