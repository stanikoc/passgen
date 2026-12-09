use clap::Parser;
use rand::{
    CryptoRng, Rng, RngExt, SeedableRng,
    rngs::{StdRng, SysRng},
};
use std::{
    io::{self, Write},
    process::{Command, Stdio},
};

const ALPHABET: &[u8] = b"abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const GROUPS: usize = 3;
const GROUP_LEN: usize = 5;

#[derive(Parser)]
#[command(about = "Generate random XXXXX-XXXXX-XXXXX passwords")]
struct Args {
    #[arg(short = 'c', long)]
    copy: bool,
}

fn generate_password<R: Rng + CryptoRng>(rng: &mut R) -> String {
    let capacity = (GROUPS * GROUP_LEN) + (GROUPS - 1);
    let mut password = String::with_capacity(capacity);
    for group in 0..GROUPS {
        if group > 0 {
            password.push('-');
        }

        for _ in 0..GROUP_LEN {
            let i = rng.random_range(0..ALPHABET.len());
            password.push(ALPHABET[i] as char);
        }
    }

    password
}

fn copy_to_clipboard(text: &str) -> io::Result<()> {
    let mut cmd = if cfg!(target_os = "macos") {
        Command::new("pbcopy")
    } else if cfg!(target_os = "windows") {
        Command::new("clip")
    } else if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        Command::new("wl-copy")
    } else {
        let mut c = Command::new("xclip");
        c.args(["-selection", "clipboard"]);
        c
    };

    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(text.as_bytes())?;
    }

    let status = child.wait()?;
    if !status.success() {
        return Err(io::Error::other("clipboard command failed"));
    }

    Ok(())
}

fn main() {
    let mut rng = StdRng::try_from_rng(&mut SysRng).expect("Entropy source unavailable");
    let password = generate_password(&mut rng);

    let args = Args::parse();
    if args.copy {
        if let Err(err) = copy_to_clipboard(&password) {
            eprintln!("Failed to copy to clipboard: {err}");
            std::process::exit(1);
        }

        println!("Password copied to clipboard.");
    } else {
        println!("{password}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_has_expected_format() {
        let mut rng = StdRng::seed_from_u64(42);
        let password = generate_password(&mut rng);

        assert_eq!(password.len(), 17);

        let parts: Vec<&str> = password.split('-').collect();
        assert_eq!(parts.len(), GROUPS);
        for part in parts {
            assert_eq!(part.len(), GROUP_LEN);
        }
    }

    #[test]
    fn password_uses_only_allowed_characters() {
        let mut rng = StdRng::seed_from_u64(123);
        for _ in 0..100 {
            let password = generate_password(&mut rng);
            for ch in password.chars().filter(|&c| c != '-') {
                assert!(
                    ALPHABET.contains(&(ch as u8)),
                    "unexpected character '{ch}' in password"
                );
            }
        }
    }

    #[test]
    fn consecutive_passwords_differ() {
        let mut rng = StdRng::seed_from_u64(99);
        let first = generate_password(&mut rng);
        let second = generate_password(&mut rng);

        assert_ne!(first, second);
    }

    #[test]
    fn cli_flags_parse_correctly() {
        let default_args = Args::try_parse_from(["passgen"]).unwrap();
        assert!(!default_args.copy);

        let short_flag = Args::try_parse_from(["passgen", "-c"]).unwrap();
        assert!(short_flag.copy);

        let long_flag = Args::try_parse_from(["passgen", "--copy"]).unwrap();
        assert!(long_flag.copy);
    }
}
