use dsa_lib::substring::find_substring_naive;

fn main() {
    // let mut  s = "A man, a plan, a canal: Panama".to_owned();
    // let bytes = s.as_bytes();

    // // println!("{}", s.is_ascii());
    // s = s.chars().filter(|x| x.is_alphanumeric()).collect();
    // let chars: Vec<char> = s.chars().collect();


    // println!("{}", s);
    if let Some(value) = find_substring_naive("Hello, World", "World"){
        println!("{}", value);
    }

}
