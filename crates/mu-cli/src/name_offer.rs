//! The question for a name, when a host name is no device name or a name is in use.

use std::io::BufRead;

use mu_config::DeviceName;

use crate::password::{self, is_yes};

/// How many random names [`random`] tries.
const TRIES: usize = 16;

/// The name of the host `host`, or the answer of the user of `input` to an offer if it is no
/// device name. The second value says whether the user answered. `flag` sets the name.
///
/// # Errors
///
/// The text of [`offer`].
pub fn host_or_offer(
    host: &str,
    flag: &str,
    input: &mut impl BufRead,
    say: &mut impl FnMut(&str),
) -> Result<(DeviceName, bool), String> {
    match DeviceName::new(host) {
        Ok(name) => Ok((name, false)),
        Err(error) => {
            let why = format!("the host name {host:?} does not fit: {}", error.reason);
            offer(&why, flag, input, say).map(|name| (name, true))
        }
    }
}

/// Says `why` there is no name, offers a random one, and gives the answer: the offer for an
/// empty line, `y` or `yes`, and else the name that the user typed. A bad name asks again.
///
/// # Errors
///
/// A text that names `flag`, for `n`, `no` or the end of `input`. The error of an `input` that
/// fails names no flag.
pub fn offer(
    why: &str,
    flag: &str,
    input: &mut impl BufRead,
    say: &mut impl FnMut(&str),
) -> Result<DeviceName, String> {
    let offered = random().ok_or_else(|| format!("{why}; set a name with {flag}"))?;
    say(why);
    loop {
        say(&format!(
            "use the name {offered}? Press Enter or type y, or type another name, or type n to stop"
        ));
        let line = password::next_line(input, "name")
            .map_err(|error| error.to_string())?
            .unwrap_or_else(|| "n".to_owned());
        match line.as_str() {
            "" => return Ok(offered),
            yes if is_yes(yes) => return Ok(offered),
            "n" | "no" => return Err(format!("no name was taken: set one with {flag}")),
            name => match DeviceName::new(name) {
                Ok(name) => return Ok(name),
                Err(error) => say(&error.to_string()),
            },
        }
    }
}

/// Two random words with a hyphen between them.
fn random() -> Option<DeviceName> {
    (0..TRIES).find_map(|_| DeviceName::new(&petname::petname(2, "-")?).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The result of an offer with `input` on stdin, and the lines that the user saw.
    fn offered(input: &str) -> (Result<DeviceName, String>, Vec<String>) {
        let mut said = Vec::new();
        let mut say = |line: &str| said.push(line.to_owned());
        let name = offer(
            "the name is in use",
            "--device",
            &mut input.as_bytes(),
            &mut say,
        );
        (name, said)
    }

    #[test]
    fn enter_takes_the_offer() {
        for input in ["\n", "\r\n", "y\n", "yes\n"] {
            let (name, said) = offered(input);
            assert_eq!(said[0], "the name is in use");
            let name = name.unwrap();
            assert!(
                said[1].contains(&format!("use the name {name}?")),
                "{said:?}"
            );
        }
    }

    #[test]
    fn another_name_takes_its_place() {
        assert_eq!(offered("blue-fox\n").0.unwrap().as_str(), "blue-fox");
    }

    #[test]
    fn a_no_names_the_flag() {
        for input in ["n\n", "no\n", ""] {
            let error = offered(input).0.unwrap_err();
            assert!(error.contains("--device"), "{input:?}: {error}");
        }
    }

    #[test]
    fn a_bad_name_asks_again() {
        let (name, said) = offered("Blue Fox\nblue-fox\n");
        assert_eq!(name.unwrap().as_str(), "blue-fox");
        assert!(said[2].contains("Blue Fox"), "{said:?}");
        assert!(said[2].contains("a to z, 0 to 9, -, _ and ."), "{said:?}");
        assert_eq!(said[1], said[3]);
    }

    #[test]
    fn a_random_name_is_a_device_name() {
        let name = random().unwrap();
        let words: Vec<&str> = name.as_str().split('-').collect();
        assert_eq!(words.len(), 2, "{name}");
        assert!(words.iter().all(|word| !word.is_empty()), "{name}");
    }

    #[test]
    fn a_host_name_that_is_no_device_name() {
        let mut said = Vec::new();
        let mut say = |line: &str| said.push(line.to_owned());
        let found = host_or_offer("my desk!", "--device", &mut "\n".as_bytes(), &mut say);
        assert!(found.unwrap().1);
        assert!(said[0].contains("my desk!"), "{said:?}");
        let found = host_or_offer("laptop", "--device", &mut "".as_bytes(), &mut |line| {
            panic!("no question for a good name: {line}")
        });
        let (name, is_offered) = found.unwrap();
        assert_eq!((name.as_str(), is_offered), ("laptop", false));
    }
}
