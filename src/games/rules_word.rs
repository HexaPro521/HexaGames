//! Guessing a word with five letters: which letters are right, and the words themselves.

use crate::rng::Rng;

pub const TRIES: usize = 6;

/// Common words, all with five different or repeated letters from a to z.
const WORDS: &str = "about above actor adult after again agree ahead alarm album alive allow alone along angel anger angle ankle apple apron \
    arena argue arrow aside award awake bacon badge baker basic basin beach beard beast begin being below bench berry birth black blade blame \
    blank blast blaze blend bless blind block bloom board boast bonus boost booth brain brake brand brave bread break brick bride brief bring \
    broad broom brown brush build bunch burst cabin cable camel candy cargo carry carve catch cause chain chair chalk charm chart chase cheap \
    check cheek cheer chess chest chief child chill choir chord civil claim class clean clear clerk cliff climb clock close cloth cloud clown \
    coach coast color coral couch count court cover crane crash cream crime crisp cross crowd crown crumb curve cycle daily dairy dance dream \
    dress drift drill drink drive eager eagle early earth eight elbow empty enemy enjoy enter equal error event exact extra fable faith fancy \
    feast fence fever field fight final first flame flash fleet float flood floor flour fluid flute focus force fresh front frost fruit \
    funny ghost giant glass globe glove grace grade grain grand grape graph grass great green greet group guard guess guest guide habit happy \
    heart heavy hedge hello honey horse hotel house human humor image index inner input jelly jewel joint judge juice knife knock label large \
    laser laugh layer learn lemon level light limit local lucky lunch magic major maple march match medal melon mercy metal model money month \
    moral motor mount mouse mouth movie music nerve night noble noise north novel nurse ocean offer olive onion opera orbit order other outer \
    owner paint panel paper party pasta patch pause peace peach pearl phone photo piano piece pilot pizza place plain plane plant plate point \
    polar pound power press price pride print prize proud pupil queen quick quiet quilt radio raise ranch range rapid reach ready relax reply \
    rider right river roast robin robot rough round route royal rural salad sauce scale scarf scene scent score scout sense serve seven shade \
    shape share shark sharp sheep sheet shelf shell shine shirt shore short shout sight silly skate skill sleep slice slide smart smile smoke \
    snack snake solid sorry sound south space spare spark speak speed spice spoon sport squad stage stair stamp stand start steam steel steep \
    stone storm story stove straw sugar sunny super sweet swift swing table taste teach thank thick thing think three throw thumb tiger tired \
    title toast today torch total touch towel tower trace track trade trail train treat trick truck trunk trust truth tulip twist uncle under \
    unity upper urban usual value video visit vital voice wagon waste watch water whale wheat wheel white whole woman world worry wound wrist \
    write wrong yacht young youth zebra";

pub fn words() -> Vec<&'static str> {
    WORDS.split_whitespace().filter(|w| w.len() == 5).collect()
}
/// The word of a day, the same for everybody. All others come before one comes again.
pub fn of_day(day: i32) -> &'static str {
    let mut all = words();
    Rng::new(5).shuffle(&mut all);
    all[day.rem_euclid(all.len() as i32) as usize]
}
pub fn any(rng: &mut Rng) -> &'static str {
    let all = words();
    all[rng.below(all.len())]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Hit {
    Not,
    Elsewhere,
    Right,
}
/// Compares a guess with the word. A letter is only marked as often as it is in the word.
pub fn compare(guess: &str, word: &str) -> [Hit; 5] {
    let (g, w) = (guess.as_bytes(), word.as_bytes());
    let mut out = [Hit::Not; 5];
    let mut left = [0u8; 256];
    for i in 0..5 {
        if g[i] == w[i] { out[i] = Hit::Right } else { left[w[i] as usize] += 1 }
    }
    for i in 0..5 {
        if out[i] == Hit::Not && left[g[i] as usize] > 0 {
            left[g[i] as usize] -= 1;
            out[i] = Hit::Elsewhere;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use Hit::*;

    #[test]
    fn letters_are_counted() {
        assert_eq!(compare("apple", "apple"), [Right; 5]);
        assert_eq!(compare("level", "eagle"), [Elsewhere, Elsewhere, Not, Elsewhere, Not]);
        assert_eq!(compare("geese", "eagle"), [Elsewhere, Elsewhere, Not, Not, Right]);
        assert_eq!(compare("speed", "house"), [Elsewhere, Not, Elsewhere, Not, Not]);
    }
    #[test]
    fn words_are_fit_and_come_in_turn() {
        let mut all = words();
        let n = all.len();
        assert!(n > 400 && all.iter().all(|w| w.bytes().all(|b| b.is_ascii_lowercase())));
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), n);
        let mut days: Vec<_> = (0..n as i32).map(|d| of_day(739_000 + d)).collect();
        days.sort_unstable();
        assert_eq!(days, all);
    }
}
