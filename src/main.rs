use clap_lite::Arg;
use clap_lite::ArgAction;
use clap_lite::ArgMatches;
use clap_lite::Command;
use clap_lite::Error;
use clap_lite::parse_args;
use clap_lite_derive::FieldNames;
use clap_lite_derive::Hello;
use clap_lite_derive::Params;

#[derive(Hello, FieldNames, Params)]
struct Cli {
    count: u32,
    name: String,
    verbose: bool,
}
fn main() {
    let args = std::env::args();

    let args_vec: Vec<String> = args.skip(1).collect();

    let command = _test_get_command();

    let parse_result = parse_args(&command, args_vec);
    _analyze_test_command(parse_result);

    println!("{}", Cli::hello());
    let names = Cli::field_names();
    for name in names.iter() {
        println!("{}", name);
    }

    let comm = Cli::command();
    println!("{}", comm.get_name());
    println!("{}", comm.debug_get_arg_count());
}

fn _describe(action: ArgAction) -> &'static str {
    match action {
        ArgAction::Set => todo!(),
        ArgAction::SetTrue => todo!(),
        ArgAction::Count => todo!(),
        ArgAction::Append => todo!(),
        _ => todo!(),
    }
}

fn _test_get_command() -> Command {
    let count_parser = Box::new(|x: &str| x.parse::<u32>().map_err(|e| e.to_string()));

    let name_parser = {
        Box::new(|x: &str| {
            if x.trim().is_empty() {
                return Err("Empty name not allowed".to_string());
            } else {
                return Ok(x.to_string());
            }
        })
    };

    Command::new("demo")
        .arg(Arg::new("count").value_parser(count_parser))
        .arg(Arg::new("name").value_parser(name_parser))
        .arg(Arg::new("verbose").action(ArgAction::SetTrue))
        .arg(Arg::new("repeat_me").action(ArgAction::Count))
        .arg(Arg::new("tag").action(ArgAction::Append))
}

fn _analyze_test_command(arg_matches_result: Result<ArgMatches, Error>) {
    match arg_matches_result {
        Ok(arg_matches) => {
            match arg_matches.try_get_one::<u32>("count") {
                Ok(gotten_option) => match gotten_option {
                    Some(gotten_value) => println!("u32: {gotten_value}"),
                    None => println!("No value found"),
                },
                Err(e) => println!("{e}"),
            }

            match arg_matches.try_get_one::<String>("name") {
                Ok(gotten_option) => match gotten_option {
                    Some(gotten_value) => println!("String: {gotten_value}"),
                    None => println!("No value found"),
                },
                Err(e) => println!("{e}"),
            }

            match arg_matches.try_get_one::<bool>("verbose") {
                Ok(gotten_option) => match gotten_option {
                    Some(gotten_value) => println!("bool: {gotten_value}"),
                    None => println!("No value found"),
                },
                Err(e) => println!("{e}"),
            }

            match arg_matches.try_get_one::<u8>("repeat_me") {
                Ok(gotten_option) => match gotten_option {
                    Some(gotten_value) => println!("u8: {gotten_value}"),
                    None => println!("No value found"),
                },
                Err(e) => println!("{e}"),
            }

            for element in arg_matches.get_many::<String>("tag") {
                match element {
                    Ok(gotten_option) => match gotten_option {
                        Some(gotten_value) => println!("u8: {gotten_value}"),
                        None => println!("No value found"),
                    },
                    Err(e) => println!("{e}"),
                }
            }
        }
        Err(e) => println!("Error testing command: {}", e.get_details()),
    }
}
