// Used for convert usb inputs from a pcap into the text
use std::fs;
use core::str;
use std::collections::HashMap;
use clap::Parser;

const LOWER_CASE_KEYS: [(&'static str, &'static str); 96] = [
    ("4", "a"),
    ("5", "b"),
    ("6", "c"),
    ("7", "d"),
    ("8", "e"),
    ("9", "f"),
    ("10", "g"),
    ("11", "h"),
    ("12", "i"),
    ("13", "j"),
    ("14", "k"),
    ("15", "l"),
    ("16", "m"),
    ("17", "n"),
    ("18", "o"),
    ("19", "p"),
    ("20", "q"),
    ("21", "r"),
    ("22", "s"),
    ("23", "t"),
    ("24", "u"),
    ("25", "v"),
    ("26", "w"),
    ("27", "x"),
    ("28", "y"),
    ("29", "z"),
    ("30", "1"),
    ("31", "2"),
    ("32", "3"),
    ("33", "4"),
    ("34", "5"),
    ("35", "6"),
    ("36", "7"),
    ("37", "8"),
    ("38", "9"),
    ("39", "0"),
    ("40", "[Enter]"), 
    ("41", "[Esc]"),
    ("42", "[Del]"),
    ("43", "[Tab]"),
    ("44", "[Space]"),  
    ("45", "-"),  
    ("46", "="),  
    ("47", "["),  
    ("48", "]"),  
    ("49", "\\"),
    ("50", " "),
    ("51", ";"),  
    ("52", "'"),  
    ("53", "`"),  
    ("54", ","),  
    ("55", "."),  
    ("56", "/"),
    ("57", "[CapsLock]"),
    ("58", "[F1]"),
    ("59", "[F2]"),
    ("60", "[F3]"),
    ("61", "[F4]"),
    ("62", "[F5]"),
    ("63", "[F6]"),
    ("64", "[F7]"),
    ("65", "[F8]"),
    ("66", "[F9]"),
    ("67", "[F10]"),
    ("68", "[F11]"),
    ("69", "[F12]"),
    ("70", "[PrintScreen]"),
    ("71", "[ScrollLock]"),
    ("72", "[PauseBreak]"),
    ("73", "[Insert]"),
    ("74", "[Home]"),
    ("75", "[PageUp]"),
    ("76", "[DeleteForward]"),
    ("77", "[End]"),
    ("78", "[PageDown]"),
    ("79", "[RightArrow]"),
    ("80", "[LeftArrow]"),
    ("81", "[DownArrow]"),
    ("82", "[UpArrow]"),
    ("83", "[NumLock]"),  
    ("84", "/"),  
    ("85", "*"),  
    ("86", "-"),  
    ("87", "+"),  
    ("88", "[Enter]"),  
    ("89", "1"),  
    ("90", "2"),  
    ("91", "3"),  
    ("92", "4"),  
    ("93", "5"),  
    ("94", "6"),  
    ("95", "7"),  
    ("96", "8"),  
    ("97", "9"),  
    ("98", "0"),  
    ("99", "."),
];

const UPPER_CASE_KEYS: [(&'static str, &'static str); 96] = [
    ("4", "A"),
    ("5", "B"),
    ("6", "C"),
    ("7", "D"),
    ("8", "E"),
    ("9", "F"),
    ("10", "G"),
    ("11", "H"),
    ("12", "I"),
    ("13", "J"),
    ("14", "K"),
    ("15", "L"),
    ("16", "M"),
    ("17", "N"),
    ("18", "O"),
    ("19", "P"),
    ("20", "Q"),
    ("21", "R"),
    ("22", "S"),
    ("23", "T"),
    ("24", "U"),
    ("25", "V"),
    ("26", "W"),
    ("27", "X"),
    ("28", "Y"),
    ("29", "Z"),
    ("30", "!"),
    ("31", "@"),
    ("32", "#"),
    ("33", "$"),
    ("34", "%"),
    ("35", "^"),
    ("36", "&"),
    ("37", "*"),
    ("38", "("),
    ("39", ")"),
    ("40", "[Enter]"), 
    ("41", "[Esc]"),
    ("42", "[Del]"),
    ("43", "[Tab]"),
    ("44", "[Space]"),  
    ("45", "_"),  
    ("46", "+"),  
    ("47", "{"),  
    ("48", "}"),  
    ("49", "|"),
    ("50", " "),
    ("51", ":"),  
    ("52", "\""),  
    ("53", "~"),  
    ("54", "<"),  
    ("55", ">"),  
    ("56", "?"),
    ("57", "[CapsLock]"),
    ("58", "[F1]"),
    ("59", "[F2]"),
    ("60", "[F3]"),
    ("61", "[F4]"),
    ("62", "[F5]"),
    ("63", "[F6]"),
    ("64", "[F7]"),
    ("65", "[F8]"),
    ("66", "[F9]"),
    ("67", "[F10]"),
    ("68", "[F11]"),
    ("69", "[F12]"),
    ("70", "[PrintScreen]"),
    ("71", "[ScrollLock]"),
    ("72", "[PauseBreak]"),
    ("73", "[Insert]"),
    ("74", "[Home]"),
    ("75", "[PageUp]"),
    ("76", "[DeleteForward]"),
    ("77", "[End]"),
    ("78", "[PageDown]"),
    ("79", "[RightArrow]"),
    ("80", "[LeftArrow]"),
    ("81", "[DownArrow]"),
    ("82", "[UpArrow]"),
    ("83", "[NumLock]"),  
    ("84", "/"),  
    ("85", "*"),
    ("86", "-"),  
    ("87", "+"),  
    ("88", "[Enter]"),  
    ("89", "1"),  
    ("90", "2"),  
    ("91", "3"),  
    ("92", "4"),  
    ("93", "5"),  
    ("94", "6"),  
    ("95", "7"),  
    ("96", "8"),  
    ("97", "9"),  
    ("98", "0"),  
    ("99", "."),
];    

fn hex_to_bytes(input_string: &str) -> Result<Vec<u8>, std::num::ParseIntError> {
    
    (0..input_string.len())
        .step_by(2)
        .map(|i| {
            input_string.get(i..i + 2)
            .map(|sub| {
                u8::from_str_radix(sub, 16)
             })
            .unwrap_or_else(|| Err("Invalid slicing".parse::<u8>().unwrap_err()))
        })
    .collect() 

}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    // Makes the output pretty
    #[arg(short, long)]
    pretty_text: bool,

    // input a file containing hex codes instead of a pcap file
    #[arg(short='x', long)]
    hex_input: bool,

    // The path to the pcap file
    path: std::path::PathBuf,
}

fn main() {
    let args = Args::parse();

    let keycodes: String = if args.hex_input == true {
        fs::read_to_string(args.path)
        .expect("No file has been passed.")
    } else {
        let mut keycodes_string = String::new();
        let builder = rtshark::RTSharkBuilder::builder()
        
        .input_path(args.path.to_str().unwrap())
        .metadata_whitelist("usb.capdata");
      

        let mut rtshark = match builder.spawn() {
            Err(err) =>  { eprintln!("Error running tshark: {err}"); return }
            Ok(rtshark) => rtshark,
        };

        while let Some(packet) = rtshark.read().unwrap_or_else(|e| {
            eprintln!("Error parsing TShark output: {e}");
            None
        }) {
            for layer in packet {
                for metadata in layer {
                    let formated_str = format!("{}{}", metadata.value(), "\n").to_string(); 
                    keycodes_string.push_str(&formated_str);
                }
            }
        }
        keycodes_string
    };

    let upper_hashmap: HashMap<String, &'static str> = UPPER_CASE_KEYS
        .iter()
        .map(|(key, value)| (key.to_string(), *value))
        .collect();

    let lower_hashmap: HashMap<String, &'static str> = LOWER_CASE_KEYS
        .iter()
        .map(|(key, value)| (key.to_string(), *value))
        .collect();

    let print_mode: &'static str = if args.pretty_text == true { "pretty" } else { "normal" };

  
    for line in keycodes.lines() {
       
        let keycode_array = hex_to_bytes(line).unwrap();
        let pressed_key: u8 = keycode_array[2];
        let modifier_key: u8 = keycode_array[0];
        if pressed_key > 3 && pressed_key < 100 {
            let keycode_str: String = pressed_key.to_string();
            
            if modifier_key == 2 {
                if print_mode == "normal" {
                    let key_press = upper_hashmap.get(&keycode_str).unwrap().to_string();
                    print!("{}", key_press);
                } else if print_mode == "pretty"{
                    let mut key_press = upper_hashmap.get(&keycode_str).unwrap().to_string();
                    if key_press == "[Space]" { key_press = " ".to_string();}
                    if key_press == "[Enter]" { key_press = "\n".to_string();}
                    print!("{}", key_press);
                } 
                
                
            } else if modifier_key == 0 {
                if print_mode == "normal" {
                    let key_press = lower_hashmap.get(&keycode_str).unwrap().to_string();
                    print!("{}", key_press);
                } else if print_mode == "pretty"{
                    let mut key_press = lower_hashmap.get(&keycode_str).unwrap().to_string();
                    if key_press == "[Space]" { key_press = " ".to_string();}
                    if key_press == "[Enter]" { key_press = "\n".to_string();}
                    print!("{}", key_press);
                }
                
            } else {
                println!("Unknown modifier key: {}", modifier_key)
            }
          
        }
       
    }
    
    
}
