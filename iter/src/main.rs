
fn print_elements(elements: &Vec<String>){
    for element in elements {
        println!("{}", element);
    }
}

fn print_elements_with_consumer_for_each(elements : &Vec<String>){
    elements
        .iter()
        .map(|el|format!("{} {}", el, el))
        .for_each(|el|println!("{}", el));
}

fn main() {
    let colors = vec![
        String::from("red"),
        String::from("green"),
        String::from("blue"),
        String::from("yellow")
    ];

    // print_elements(&colors);
    print_elements_with_consumer_for_each(&colors);
    // let mut colors_iter =  colors.iter();
    //
    // println!("{:#?}", colors_iter.next());
    // println!("{:#?}", colors_iter.next());
    // println!("{:#?}", colors_iter.next());
    // println!("{:#?}", colors_iter.next());
}
