use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args().nth(1).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Usage: day1 <chemin-vers-le-fichier-txt>",
        )
    })?;

    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut occurences: std::collections::HashMap<i32, i32> = std::collections::HashMap::new();
    for line in reader.lines() {
        let _line = line?;
        occurences
            .entry(_line.parse::<i32>()?)
            .and_modify(|e| *e += 1)
            .or_insert(1);
    }
    let mut count_vec: Vec<(&i32, &i32)> = occurences.iter().collect();
    count_vec.sort_by(|a, b| b.1.cmp(a.1));
    println!(
        "Les trois nombres les plus fréquents sont : {} {} {}",
        count_vec[0].0, count_vec[1].0, count_vec[2].0
    );
    println!(
        "Leur produit est : {}",
        count_vec[0].0 * count_vec[1].0 * count_vec[2].0
    );
    println!(
        "Les trois nombres les moins fréquents sont : {} {} {}",
        count_vec[count_vec.len() - 1].0,
        count_vec[count_vec.len() - 2].0,
        count_vec[count_vec.len() - 3].0
    );
    println!(
        "Leur produit est : {}",
        count_vec[count_vec.len() - 1].0
            * count_vec[count_vec.len() - 2].0
            * count_vec[count_vec.len() - 3].0
    );

    Ok(())
}
