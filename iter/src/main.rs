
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

fn to_uppercase_string(elements : &[String]) -> Vec<String> {
    elements
        .iter()
        .map(|el|el.to_uppercase())
        .collect::<Vec<String>>()
}

fn move_elements(vec_a : Vec<String>, vec_b : &mut Vec<String>) {
    vec_a.into_iter().for_each(|el| vec_b.push(el))
}

fn explode(elements : &[String]) -> Vec<Vec<String>> {
    elements
        .iter()
        .map(|el| 
            el.chars()
                .map(|c| c.to_string())
                .collect()
        ).collect()
}

fn find_color_or(elements: &[String], search: &str, fallback : &str) -> String {
    elements
        .iter()
        .find(|el| el.contains(search))
        .map_or(
            String::from(fallback), 
            |el | el.to_lowercase()
        )
} 
fn main() {
    let colors = vec![
        String::from("red"),
        String::from("green"),
        String::from("blue"),
        String::from("yellow")
    ];

    // print_elements(&colors);
    // shorten_string(&mut colors);
    // let uppercased = to_uppercase_string(&colors);
    // print_elements(&uppercased);
    
    // let mut destination = vec![];
    // move_elements(colors, &mut destination);
    // 
    // print_elements(&destination);
    
    // let exploded = explode( &colors);
    // println!("{:#?}", exploded);
    
    let found_color = find_color_or(&colors, "akps", "purple");
    println!("{}", found_color);
    // print_elements_with_consumer_for_each(&colors[1..3]);
    // let mut colors_iter =  colors.iter();
    //
    // println!("{:#?}", colors_iter.next());
    // println!("{:#?}", colors_iter.next());
    // println!("{:#?}", colors_iter.next());
    // println!("{:#?}", colors_iter.next());
}
