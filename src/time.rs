use std::io;
use time::macros::format_description;
use time::OffsetDateTime;

pub fn time() -> Result<(), Box<dyn std::error::Error>>{
    let mut ask = String::new();
    println!("time checking...");
    let utc_now = OffsetDateTime::now_utc();
    let local_now = OffsetDateTime::now_local()?;

    println!("Current UTC time: {}", utc_now.format(&format_description!("[year]-[month]-[day] [hour]:[minute]:[second]"))?);
    println!("Current local time: {}", local_now.format(&format_description!("[year]-[month]-[day] [hour]:[minute]:[second]"))?);

    println!("Please check if the time is correct. If it is correct, please enter 'y'. If it is incorrect, please enter 'n'.");
    println!("no enforce UTC timezone");
    println!("time is same?");

    io::stdin()
        .read_line(&mut ask)
        .expect("error A001! :(");

    if ask.trim() == "y" {
        println!("ok! :)");
    }else {
        println!("error B002! :(");
        return Err(Box::new(io::Error::new(io::ErrorKind::Other, "error B002! :(")));
    }
    Ok(())

}