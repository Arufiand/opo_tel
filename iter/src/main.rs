
fn print_elements(elements: &Vec<String>){
    for element in elements {
        println!("{}", element);
    }
}

fn print_elements_with_consumer_for_each(elements : &[String]){
    elements
        .iter()
        .map(|el|format!("{} {}", el, el))
        .for_each(|el|println!("{}", el));
}

fn shorten_string( elements : &mut [String]) {
    elements
        .iter_mut()
        .for_each(|el| {
            el.truncate(1);
            println!("{:#?}", el);
        })
}

fn main() {
    let mut colors = [
        String::from("red"),
        String::from("green"),
        String::from("blue"),
        String::from("yellow")
    ];

    // print_elements(&colors);
    shorten_string(&mut colors);
    // print_elements_with_consumer_for_each(&colors[1..3]);
    // let mut colors_iter =  colors.iter();
    //
    // println!("{:#?}", colors_iter.next());
    // println!("{:#?}", colors_iter.next());
    // println!("{:#?}", colors_iter.next());
    // println!("{:#?}", colors_iter.next());
}
