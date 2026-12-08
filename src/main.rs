use std::io;
use std::fs;
use std::path;

mod games;
mod api;
mod check;
mod json;
mod tui;
mod ui;



use crate::check::time;
/* if use async api
use crate::api::valorant_api;
use crate::api::lol_api;
use crate::api::dota2_api;
use crate::api::csgo_api;*/
use crate::api::api;
use crate::games::gusee_cil;
use crate::json::print_matches;
use crate::tui::tui;
use crate::ui::main_ui;

#[tokio::main]
async fn main(){
    let mut ask = String::new();

    println!("Welcome LingXi Schedule! :)");
    println!("1.gui");
    println!("2.debug/tty cil");
    println!("3.tui");
    println!("4.games");

    io::stdin()
        .read_line(&mut ask)
        .expect("error A001! :(");
    
    if ask.trim() == "1"{
        main_ui();
    }
    if ask.trim() == "4"{
        gusee_cil()
    }
    if ask.trim() == "2"{
        // very shoddy and terrible? cuz this is a toy project!! if need better functions, please wait subsequest version!!!
        println!("tty cil is have a lot of inhumane behaviors, only recommend for use debug and check!!! :)");
        println!("tty cil,last version can add more functions!!");
        let mut ask_cil = String::new();

        println!("Do you want to update the cache? (y/n)");
        io::stdin()
            .read_line(&mut ask_cil)
            .expect("error A001! :(");
        if ask_cil.trim() == "y"{

            if let Err(e) = time(){
                eprintln!("Error: {}",e);
                return;
            }
            if let Err(e) = api().await{
                eprintln!("Error: {}", e)
            }

            for (src, dst) in [
                ("cache_valorant.json", "src/json/valorant.json"),
                ("cache_lol.json", "src/json/lol.json"),
                ("cache_dota2.json", "src/json/dota2.json"),
                ("cache_csgo.json", "src/json/csgo.json"),
            ] {
                if let Err(e) = fs::copy(src, dst) {
                    eprintln!("Error: B002 :( {} -> {}: {}", src, dst, e);
                }
            }

            print_matches();
        }
        if ask_cil.trim() == "n"{
            print_matches();
        }
    }

    if ask.trim() == "3"{
        tui().await;
    }
}
