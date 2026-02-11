fn main() {
    let is_concert: bool = true;
    let is_event: bool = is_concert;

    //is_concert won't be printed
    println!("\x1b[36m{is_concert} & {is_event}\x1b[0m");
    //is_concert was printed =P
        /*
                Primitive types implements the .copy() method,
            so when is_event = is_concert hapenns in the code,
            Rust implicity uses is_event = is_concert.copy().
        */

    let sushi: &str = "Salmon";
    let dinner: &str = sushi;
    /*
            Both will be printed because they are litteral
        strings, so they're putted in the binary code of the
        compiled program and, as they are references for that
        litteral string in the binary code, none of them own
        the string, and both will lead to the string.
    */
    println!("\x1b[33m{sushi} & {dinner}\x1b[0m");

    let sushi2: String = String::from("Bacalhau");
    let mut dinner2: String = sushi2;
    /*
            Variable sushi2 won't be printed, for there is
        a data in heap area for sushi2, and the ownership of
        that heap data is passed to dinner2 in line 26, so
        sushi2 no more can be accessed.
    */

    let meal: String = String::from("Burger and Fries");
    eat_meal(meal);
    //Won't be printed
    //println!("{meal}");
    //Wasn't printed =D

    /*
            This String borrows it's ownership to the
        variable at the eat_meal method. When the method is
        processed, as it doesn't give back the ownership of
        the heap area of that String, the data in the heap
        is cleared with impliced method .clear().
    */

    dinner2 = eat_meal_but_dont_destroy_it(dinner2);
    println!("\x1b[31m{dinner2}(meal) is empty now\x1b[0m");
}

fn eat_meal(_meal: String) {}

fn eat_meal_but_dont_destroy_it(mut meal: String) -> String {
    meal.clear();
    meal
}
