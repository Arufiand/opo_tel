use std::fs;
use std::io::Error;


fn main() {
    match fs::read_to_string("logs.txt") {
        Ok(contents) => {
            println!("{:?}", contents.len());
        }
        Err(error) => {
            println!("{:?}", error);
        }
    }

    // match divide(3.0,0.0) {
    //     Ok(results_of_division) => {
    //         println!("{}", results_of_division);
    //     }
    //     Err(e) => {
    //         println!("{}", e);
    //     }
    // }
    //
    // match validate_email(String::from("al@abc.com")) {
    //     Ok(..) => {
    //         println!("Email is valid");
    //     }
    //     Err(e) => {
    //         println!("{}", e);
    //     }
    // }
}



// fn divide (a:f64, b:f64) -> Result<f64,Error> {
//     if b == 0.0 {
//         Err(Error::other("Cant divide by zero"))
//     } else {
//         Ok(a / b)
//     }
// }
//
//
// fn validate_email(email : String) -> Result<(),Error> {
//     if email.contains("@") {
//         Ok(())
//     } else {
//         Err(Error::other("Email is invalid"))
//     }
// }