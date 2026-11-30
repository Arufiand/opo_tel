// #[derive(Debug)]
// enum Media {
//     Book {title : String, author : String},
//     Movie{title : String, director : String},
//     Audiobook {title : String},
//     Placeholder,
//     Podcast (u32)
// }
//
// impl Media {
//     fn description(&self) -> String {
//         // if let Media::Book { title, author } = self {
//         //     format!("Book : {} Author : {}", title, author)
//         // } else if let Media::Movie { title, director } = self {
//         //     format!("Movie: {} Director : {}", title, director)
//         // } else if let Media::Audiobook { title } = self {
//         //     format!("Audiobook: title: {}", title)
//         // }
//         // else {
//         //     String::from("Media Description")
//         // }
//
//         match self {
//             Media::Book {title, author} => {
//                 format!("Book : {} Author : {}", title, author)
//             }
//             Media::Movie {title, director} => {
//                 format!("Movie : {} Director : {}", title, director)
//             }
//             Media::Audiobook {title} => {
//                 format!("Audiobook : {}", title)
//             }
//             Media::Podcast(id) => {
//                 format!("Podcast : {}", id)
//             }
//             Media::Placeholder => {
//                 "Placeholder".to_string()
//             }
//         }
//     }
// }
// #[derive(Debug)]
// struct Catalog {
//     items : Vec<Media>,
// }
//
// impl Catalog {
//     fn new() -> Catalog {
//         Catalog { items : Vec::new() }
//     }
//
//     fn add(&mut self, media : Media) {
//         self.items.push(media)
//     }
//
//     fn get_by_index(&self, idx: usize) -> Option<&Media> {
//         if self.items.len() > idx {
//             Some(&self.items[idx])
//         }
//         else {
//             None
//         }
//     }
// }
//
//
// fn print_media(media: Media) {
//     println!("{:#?}", media);
// }
//
// fn main() {
//     let audiobook = Media::Audiobook{title : String::from("An Audiobook")};
//     let good_movie = Media::Movie{title : String::from("GoodMovie"), director : String::from("GoodMovie")};
//     let bad_book = Media::Book{title : String::from("BadBook"), author: String::from("BadBook")};
//     let podcast = Media::Podcast(10);
//     let placeholder = Media::Placeholder;
//     let mut catalog = Catalog::new();
//
//     catalog.add(audiobook);
//     catalog.add(good_movie);
//     catalog.add(bad_book);
//     catalog.add(podcast);
//     catalog.add(placeholder);
//
//     let item = catalog.get_by_index(40);
//     let placeholder = Media::Placeholder;
//
//     // println!("{:#?}", item.unwrap());
//     // println!("{:#?}", item.expect("expect media"));
//
//     println!("{:#?}", item.unwrap_or(&placeholder));
//     // println!("{}",audiobook.description());
//     // println!("{}",good_movie.description());
//     // println!("{}",bad_book.description());
//
//     // println!("{:#?}",catalog);
//
//     // match catalog.items.get(10) {
//     //     Some(value) => {
//     //         println!("{:#?}", value);
//     //     }
//     //     None => {
//     //         println!("Nothing Found");
//     //     }
//     // }
//
//     // match catalog.get_by_index(0){
//     //     MightHaveAValue::ThereIsAValue(value) => {
//     //         println!("{:#?}", value);
//     //     }
//     //     MightHaveAValue::NoValueAvailable => {
//     //         println!("NoValueAvailable");
//     //     }
//     // }
//
//     // if let Some(value) = catalog.get_by_index(9990) {
//     //     println!("Item in pattern match : {:#?}", value)
//     // } else {
//     //     println!("No Item in pattern match")
//     // }
//
//     // match catalog.get_by_index(0){
//     //     Some(value) => {
//     //         println!("{:#?}", value);
//     //     }
//     //     None => {
//     //         println!("NoValueAvailable");
//     //     }
//     // }
// }
//

// TODO:
// 1) Safely access the first account in the 'accounts' vector using the 
//    .first_mut() method. 
// 2) '.first_mut()' returns an Option whose Some variant is a mutable ref to 
//     an Account. Use a 'match' statement to figure out if
//     you have a Some or a None
// 3) In the Some case, set the balance of the account to 30, then print the account
// 4) In the None case, print the message "No account found"
// Hint: You might have to add in the 'mut' keyword somewhere...

#[derive(Debug)]
struct Account {
    balance: i32
}

fn main() {
    let mut accounts: Vec<Account> = vec![
        Account { balance: 0 },
        Account { balance: 10 }
    ];

   match accounts.first_mut() { 
       Some(account) => {
           account.balance += 100;
           println!("{}", account.balance);
       }
       None => {
           println!("No accounts found");
       }
   }    
    // Add code here:
}







