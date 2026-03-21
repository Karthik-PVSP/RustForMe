fn main(){
    let x = 5;
    println!("x is {}", x);
    
    let favorite_hero = "karthik";
    println!("{} is awesome", favorite_hero);
    // 2nd example shown
    let mut score=10;
    score+=5;
    println!("Score after the bonus is {}", score);
    //2 nd example exercise.
    let mut pizza_slices=2;
    pizza_slices+=3;
    println!("Pizza slices now {}", pizza_slices);
    // 3rd example shown.
    let spaces="   ";
    let spaces=spaces.len();//Shadowing: new binding with same name now with integer type.
    println!("Number of spaces is {}", spaces);
    // 3rd example exercise.
    let shadow = "7";
    let shadow = shadow.parse::<i32>().unwrap() + 1;
    println!("{}", shadow);
    //4th example : mutating heap data: string and push_str.
    let mut name = String::from("Karthik");
    name.push_str(" pan");//append to heap allocated string.
    println!("Full name is {}", name);
    //4th example exercise.
    let mut fan:String=String::from("I Love");
    fan.push_str(" Rust");
    println!("{}", fan);
    //5th example: mutate and then lock with shadowing.
    let hero="Goku";
    let mut snacks=3;
    snacks+=2;
    let snacks=snacks;// shadowing back to immutable binding to lock it.
    println!("{} has {} snacks sharing is caring.", hero, snacks);
    //5th example exercise.
    let mut health=100;
    health-=30;
    let health=health;// shadowing back to immutable binding to lock it.
    println!("Remaining health is: {}", health);


}
