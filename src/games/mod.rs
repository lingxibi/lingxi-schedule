// Yes , a toy code.

use std::io; 
use std::cmp::Ordering;
use rand::RngExt;

pub fn gusee_cil(){
println!("Gusee a nember!");
    let mut rng =rand::rng();
    let secret_number:i32 = rng.random_range(1..=100);
    loop{
        println!("input a neber,input exit over");
        let mut gusee = String::new();

        io::stdin()
            .read_line(&mut gusee)
            .expect("Failed to read line! :(");

        if gusee.trim() == "exit"{
            println!("bye!!! :)");
            break;
        };
        
        if gusee.trim() == "help"{
            let mut help_number:i32 = secret_number / 2;
            let help_random:i32 = rng.random_range(1..=7);
            help_number = help_number + help_random;
            println!("the nember = ({} - 1~10)*2", help_number);
            continue;
        };




        let gusee:i32 = match gusee.trim().parse(){
            Ok(num) => num,
            Err(_) => {
                println!("no nember!!!");
                continue;
            }

        };
        
        println!("You gusee nember is {}", gusee);

        match gusee.cmp(&secret_number){
            Ordering::Less => println!("Too small! You can input help."),
            Ordering::Greater => println!("Too big! You can input help."),
            Ordering::Equal => {
                println!("Good you win!");
                break;
            }
        }
    }
}