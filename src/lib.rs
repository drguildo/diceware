pub fn generate_password(wordlist: &[String], num_words: u8) -> String {
    use rand::Rng;

    let mut rng = rand::rng();
    (0..num_words)
        .map(|_| wordlist[rng.random_range(0..wordlist.len())].clone())
        .collect::<Vec<_>>()
        .join(" ")
}
