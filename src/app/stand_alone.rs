use std::path::Path;

use crate::{
    helpers::{
        help::print_help_img,
        path::{get_abs_path, get_existing_abs_path, get_may_exist_abs_path},
        patterns::expand_patterns,
    },
    operations::{
        add::add_to_img, build::rebuild_img, create::create_empty_img, extract::extract_from_img,
        find::find_in_img, list::list_img, list_names::list_names_img, remove::remove_from_img,
    },
};

pub fn run_stand_alone(args: Vec<String>) -> std::io::Result<()> {
    let flag: &str = &args[1];

    match flag {
        "--help" => {
            print_help_img(&args[0]);
        }
        "-b" => {
            if args.len() >= 3
                && let Some(img_path) = get_abs_path(&args[2])
                && img_path.extension().is_some_and(|ext| ext == "img")
            {
                rebuild_img(img_path, None, &args[2])?;
            } else {
                println!("Try: {} --help, for more details", args[0]);
            }
        }
        "-c" => {
            if args.len() >= 3
                && let Some(img_path) = get_may_exist_abs_path(&args[2])
            {
                create_empty_img(img_path, &args[2])?;
            } else {
                println!("Try: {} --help, for more details", args[0]);
            }
        }
        "-l" => {
            if args.len() >= 3
                && let Some(img_path) = get_abs_path(&args[2])
                && img_path.extension().is_some_and(|ext| ext == "img")
            {
                list_img(img_path, None, &args[2], true, false)?;
            } else {
                println!("Try: {} --help, for more details", args[0]);
            }
        }
        "-lc" => {
            if args.len() >= 3
                && let Some(img_path) = get_abs_path(&args[2])
                && img_path.extension().is_some_and(|ext| ext == "img")
            {
                list_img(img_path, None, &args[2], true, true)?;
            } else {
                println!("Try: {} --help, for more details", args[0]);
            }
        }
        "-ls" => {
            if args.len() >= 3
                && let Some(img_path) = get_abs_path(&args[2])
                && img_path.extension().is_some_and(|ext| ext == "img")
            {
                list_names_img(img_path, None, &args[2])?;
            } else {
                println!("Try: {} --help, for more details", args[0]);
            }
        }
        "-f" => {
            if args.len() >= 4
                && let Some(img_path) = get_abs_path(&args[3])
                && img_path.extension().is_some_and(|ext| ext == "img")
            {
                find_in_img(&args[2], img_path, None, &args[3], true)?;
            } else {
                println!("Try: {} --help, for more details", args[0]);
            }
        }
        "-fc" => {
            if args.len() >= 4
                && let Some(img_path) = get_abs_path(&args[3])
                && img_path.extension().is_some_and(|ext| ext == "img")
            {
                find_in_img(&args[2], img_path, None, &args[3], false)?;
            } else {
                println!("Try: {} --help, for more details", args[0]);
            }
        }
        "-a" => {
            if args.len() < 4 {
                println!("Try: {} --help, for more details", args[0]);
            }
            let img_arg = args.last().unwrap();
            if let Some(img_path) = get_abs_path(img_arg)
                && img_path.extension().is_some_and(|ext| ext == "img")
            {
                let patterns = args[2..args.len() - 1].to_vec();
                let files = expand_patterns(&patterns);
                add_to_img(files, img_path, None, img_arg, true)?;
            } else {
                println!("Try: {} --help, for more details", args[0]);
            }
        }
        "-r" => {
            if args.len() >= 4
                && let Some(img_path) = get_abs_path(args.last().unwrap())
                && img_path.extension().is_some_and(|ext| ext == "img")
            {
                let img_arg = args.last().unwrap();
                let patterns = args[2..args.len() - 1].to_vec();
                remove_from_img(patterns, img_path, None, img_arg, false, true)?;
            } else {
                println!("Try: {} --help, for more details", args[0]);
            }
        }
        "-re" => {
            if args.len() >= 4
                && let Some(img_path) = get_abs_path(args.last().unwrap())
                && img_path.extension().is_some_and(|ext| ext == "img")
            {
                let img_arg = args.last().unwrap();
                let patterns = args[2..args.len() - 1].to_vec();
                remove_from_img(patterns, img_path, None, img_arg, true, true)?;
            } else {
                println!("Try: {} --help, for more details", args[0]);
            }
        }
        "-e" => {
            if args.len() >= 4
                && Path::new(&args[2]).components().count() == 1
                && Path::new(&args[2]).file_name().is_some()
                && let Some(file_path) = get_existing_abs_path(&args[2])
                && let Some(img_path) = get_abs_path(&args[3])
                && img_path.extension().is_some_and(|ext| ext == "img")
            {
                println!(
                    "User trying to Replace: file {:?} in {:?}",
                    file_path, img_path
                );
                println!("Replace functionality Not Yet implemented");
            } else {
                println!("Try: {} --help, for more details", args[0]);
            }
        }
        "-x" => {
            if args.len() >= 4
                && let Some(img_path) = get_abs_path(&args[3])
                && img_path.extension().is_some_and(|ext| ext == "img")
            {
                extract_from_img(&args[2], img_path, None, &args[3], true)?;
            } else {
                println!("Try: {} --help, for more details", args[0]);
            }
        }
        "-xa" => {
            if args.len() >= 3
                && let Some(img_path) = get_abs_path(&args[2])
                && img_path.extension().is_some_and(|ext| ext == "img")
            {
                extract_from_img("", img_path, None, &args[2], true)?;
            } else {
                println!("Try: {} --help, for more details", args[0]);
            }
        }
        _ => {
            println!("Unknown flag {}", flag);
            println!("Try: {} --help", args[0]);
        }
    };

    Ok(())
}
