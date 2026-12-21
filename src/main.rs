/*lingxi-schedule - a pandascore api tui schedule viewer
Copyright (C) 2026 lingxibi <qwqw9102@163.com>

This program is free software: you can redistribute it and/or modify
it under the terms of the GNU Affero General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.

This program is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
GNU Affero General Public License for more details.

You should have received a copy of the GNU Affero General Public License
along with this program.  If not, see <https://www.gnu.org/licenses/>. */
use std::io;
//use std::path;

mod check;
mod clients;
mod games;
mod json;
mod models;
#[path = "ui/mod.rs"]
//mod ui;
use crate::check::time;
/* if use async api
use crate::api::valorant_api;
use crate::api::lol_api;
use crate::api::dota2_api;
use crate::api::csgo_api;*/
use crate::clients::clients;
use crate::clients::ui::clients_cache;
use crate::games::gusee_cil;
//use crate::ui::ui;

#[tokio::main]
async fn main() {
    let mut ask = String::new();

    println!("Welcome LingXi Schedule! :)");
    println!("1.gui");
    println!("2.debug/tty cil");
    println!("3.games");

    io::stdin()
        .read_line(&mut ask)
        .expect("error form: lllegal character! :(");

    /*if ask.trim() == "1"{
        main_ui();
    }*/
    if ask.trim() == "3" {
        gusee_cil()
    }
    if ask.trim() == "2" {
        // very shoddy and terrible? cuz this is a toy project!! if need better functions, please wait subsequest version!!!
        /*println!("tty cil is have a lot of inhumane behaviors, only recommend for use debug and check!!! :)");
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
        }*/
        if let Err(e) = clients_cache().await {
            eprintln!("Error: {}", e)
        }
        if let Err(e) = clients().await {
            eprintln!("Error: {}", e);
        }
    }

    if ask.trim() == "1" {
        println("hi");
        //ui().await;
    }
}
