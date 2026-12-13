//! The quiz and the daily challenge.
//!
//! Every quiz question is built from a seed, so the server checks an answer by
//! rebuilding the question from the seed in the form: nothing is stored on the
//! server. Scores, streaks and daily progress live in the player's cookies.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::animal::Animal;
use crate::database;

// ---------- randomness ----------

/// A small, seedable random number generator (SplitMix64). The same seed
/// always gives the same question, which is what lets answers be checked.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n`.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }

    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

/// A fresh, unpredictable seed for a new question.
pub fn random_seed() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
    h.finish()
}

// ---------- settings ----------

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Level {
    Easy,
    Medium,
    Hard,
}

impl Level {
    pub const ALL: [Level; 3] = [Level::Easy, Level::Medium, Level::Hard];

    pub fn key(self) -> &'static str {
        match self {
            Level::Easy => "easy",
            Level::Medium => "medium",
            Level::Hard => "hard",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Level::Easy => "Easy",
            Level::Medium => "Medium",
            Level::Hard => "Hard",
        }
    }

    pub fn parse(s: &str) -> Option<Level> {
        Level::ALL.into_iter().find(|l| l.key() == s.trim().to_lowercase())
    }

    /// How many answers to choose from.
    pub fn choices(self) -> usize {
        match self {
            Level::Easy => 3,
            Level::Medium => 4,
            Level::Hard => 6,
        }
    }

    /// Points for a correct answer, before any streak bonus.
    pub fn points(self) -> u32 {
        match self {
            Level::Easy => 1,
            Level::Medium => 2,
            Level::Hard => 3,
        }
    }

    pub fn describe(self, kind: Kind) -> &'static str {
        match (kind, self) {
            (Kind::Traits, Level::Easy) => "3 choices from different groups, plenty of clues",
            (Kind::Traits, Level::Medium) => "4 choices, fewer clues and no group given",
            (Kind::Traits, Level::Hard) => "6 lookalikes from the same group, body clues only",
            (Kind::Silhouette, Level::Easy) => "3 choices from different groups, plus where it lives",
            (Kind::Silhouette, Level::Medium) => "4 choices, outline only",
            (Kind::Silhouette, Level::Hard) => "6 lookalikes from the same group, outline only",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Read a list of clues about the animal's body and way of life.
    Traits,
    /// See only the animal's outline.
    Silhouette,
}

impl Kind {
    pub const ALL: [Kind; 2] = [Kind::Traits, Kind::Silhouette];

    pub fn key(self) -> &'static str {
        match self {
            Kind::Traits => "traits",
            Kind::Silhouette => "silhouette",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Traits => "Guess from clues",
            Kind::Silhouette => "Guess the silhouette",
        }
    }

    pub fn parse(s: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.key() == s.trim().to_lowercase())
    }
}

// ---------- clues ----------

#[derive(Clone, Debug, PartialEq)]
pub struct Clue {
    pub label: &'static str,
    pub text: String,
}

fn clue(label: &'static str, text: impl Into<String>) -> Clue {
    Clue { label, text: text.into() }
}

/// Words that would give the answer away: the common name, aliases, genus and
/// species, split into single words.
fn give_aways(a: &Animal) -> Vec<String> {
    const KEEP: [&str; 6] = ["the", "and", "of", "common", "great", "giant"];
    let mut words = Vec::new();
    let names = [a.common_name, a.taxonomy.genus, a.taxonomy.species].into_iter().chain(a.aliases.iter().copied());
    for name in names {
        for w in name.split(|c: char| !c.is_alphabetic()) {
            let w = w.to_lowercase();
            if w.chars().count() >= 3 && !KEEP.contains(&w.as_str()) && !words.contains(&w) {
                words.push(w);
            }
        }
    }
    words
}

/// Replace every word that names the animal (including plurals) with "___".
pub fn redact(text: &str, a: &Animal) -> String {
    let hidden = give_aways(a);
    let is_hidden = |w: &str| {
        let w = w.to_lowercase();
        hidden.iter().any(|h| w == *h || w.strip_suffix('s') == Some(h) || w.strip_suffix("es") == Some(h))
    };
    let mut out = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if !word.is_empty() {
            out.push_str(if is_hidden(word) { "___" } else { word });
            word.clear();
        }
    };
    for c in text.chars() {
        if c.is_alphabetic() {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

fn article(group: &str) -> String {
    let g = group.to_lowercase();
    let a = if g.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
    format!("It's {a} {g}")
}

fn size(a: &Animal) -> Clue {
    let p = &a.physical;
    clue("Size", format!("{} ({})", p.length_cm.as_length(), p.length_type.label().to_lowercase()))
}

fn moves(a: &Animal) -> Clue {
    let m: Vec<&str> = a.traits.movement.iter().map(|m| m.label()).collect();
    clue("Moves by", m.join(", "))
}

fn body(a: &Animal) -> Clue {
    let p = &a.physical;
    let legs = match p.legs {
        0 => "no legs".to_string(),
        1 => "1 leg".to_string(),
        n => format!("{n} legs"),
    };
    clue("Body", format!("{}; {legs}", p.covering.label()))
}

fn eyes(a: &Animal) -> Clue {
    clue("Eyes", format!("{} · {}", a.eyes_summary(), a.physical.eyes.kind.label()))
}

fn lives_in(a: &Animal) -> Clue {
    clue("Lives in", redact(a.region(), a))
}

fn status(a: &Animal) -> Option<Clue> {
    a.history.lived.map(|when| clue("Extinct", format!("Lived {when}")))
}

fn fact(a: &Animal, pick: usize) -> Option<Clue> {
    let facts = a.traits.notable;
    (!facts.is_empty()).then(|| clue("Fact", redact(facts[pick % facts.len()], a)))
}

/// Clues for a quiz question. Harder levels give fewer, less direct clues.
pub fn clues(a: &Animal, level: Level, kind: Kind, fact_pick: usize) -> Vec<Clue> {
    let t = &a.traits;
    let group = clue("Group", article(a.taxonomy.group()));
    match (kind, level) {
        // The group would give the answer away when the choices are from different groups.
        (Kind::Silhouette, Level::Easy) => vec![lives_in(a)],
        (Kind::Silhouette, _) => Vec::new(),
        (Kind::Traits, Level::Easy) => {
            let mut c = vec![group, lives_in(a), clue("Diet", t.diet.label()), size(a), moves(a)];
            c.extend(status(a));
            c.extend(fact(a, fact_pick));
            c
        }
        (Kind::Traits, Level::Medium) => {
            let mut c = vec![size(a), body(a), clue("Diet", t.diet.label()), lives_in(a)];
            c.extend(status(a));
            c.extend(fact(a, fact_pick));
            c
        }
        (Kind::Traits, Level::Hard) => vec![
            size(a),
            body(a),
            clue("Lifespan", a.physical.lifespan_years.map_or("Not known yet".to_string(), |l| l.as_lifespan())),
            eyes(a),
            clue("Diet", t.diet.label()),
        ],
    }
}

// ---------- questions ----------

pub struct Question {
    pub seed: u64,
    pub answer: &'static Animal,
    /// The choices, shuffled; one of them is the answer.
    pub options: Vec<&'static Animal>,
    pub clues: Vec<Clue>,
}

/// Animals that can be asked about. A silhouette only works if no other
/// animal has the same picture, so silhouettes use animals with a unique icon.
pub fn pool(kind: Kind, icon: fn(&Animal) -> &'static str) -> Vec<&'static Animal> {
    let all: Vec<&'static Animal> = database::all().collect();
    match kind {
        Kind::Traits => all,
        Kind::Silhouette => {
            all.iter().copied().filter(|a| all.iter().filter(|b| icon(b) == icon(a)).count() == 1).collect()
        }
    }
}

/// Build the question for `seed`. The same arguments always give the same question.
///
/// `only` limits which animals can be the answer (a study list); empty means
/// any. The wrong choices still come from the whole database.
pub fn question(
    seed: u64,
    level: Level,
    kind: Kind,
    icon: fn(&Animal) -> &'static str,
    only: &[&'static Animal],
) -> Question {
    let mut rng = Rng::new(seed);
    let mut pool = pool(kind, icon);
    let in_list: Vec<&'static Animal> =
        pool.iter().copied().filter(|a| only.iter().any(|o| o.common_name == a.common_name)).collect();
    if !in_list.is_empty() {
        pool = in_list;
    }
    let answer = pool[rng.below(pool.len())];
    let fact_pick = rng.below(8);
    let clues = clues(answer, level, kind, fact_pick);
    let group = answer.taxonomy.group();

    // Choices that can't be told apart from the answer by the clues shown are
    // left out, so there is always exactly one right answer.
    let candidates: Vec<&'static Animal> = database::all()
        .filter(|a| a.common_name != answer.common_name)
        .filter(|a| kind == Kind::Silhouette || self::clues(a, level, kind, fact_pick) != clues)
        .collect();
    let (mut preferred, mut rest): (Vec<&'static Animal>, Vec<&'static Animal>) =
        candidates.into_iter().partition(|a| match level {
        Level::Easy => a.taxonomy.group() != group,
        Level::Medium => true,
        Level::Hard => a.taxonomy.group() == group,
        });
    rng.shuffle(&mut preferred);
    rng.shuffle(&mut rest);

    let mut options = vec![answer];
    // On easy, use one animal per group so the choices are clearly different.
    for a in preferred.into_iter().chain(rest) {
        if options.len() == level.choices() {
            break;
        }
        let same_group = options.iter().any(|o| o.taxonomy.group() == a.taxonomy.group());
        if level == Level::Easy && same_group {
            continue;
        }
        options.push(a);
    }
    rng.shuffle(&mut options);
    Question { seed, answer, options, clues }
}

// ---------- scores ----------

/// A player's running totals, stored in a cookie as dot-separated numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub score: u32,
    pub streak: u32,
    pub best: u32,
    pub answered: u32,
    pub correct: u32,
    /// The last question answered, so answering it again doesn't score twice.
    pub last_seed: u64,
}

impl Stats {
    pub fn parse(s: &str) -> Stats {
        let n: Vec<u64> = s.split('.').filter_map(|x| x.parse().ok()).collect();
        if n.len() != 6 {
            return Stats::default();
        }
        let u = |i: usize| u32::try_from(n[i]).unwrap_or(0);
        Stats { score: u(0), streak: u(1), best: u(2), answered: u(3), correct: u(4), last_seed: n[5] }
    }

    pub fn encode(&self) -> String {
        format!("{}.{}.{}.{}.{}.{}", self.score, self.streak, self.best, self.answered, self.correct, self.last_seed)
    }

    pub fn accuracy(&self) -> u32 {
        (self.correct * 100).checked_div(self.answered).unwrap_or(0)
    }

    pub fn rank_name(&self) -> &'static str {
        match self.level() {
            0 => "Nature Newcomer",
            1 => "Curious Explorer",
            2 => "Wildlife Tracker",
            3 => "Animal Naturalist",
            4 => "Species Expert",
            _ => "Legendary Zoologist",
        }
    }

    pub fn level(&self) -> u32 {
        let thresholds = [25, 75, 150, 300, 500];
        thresholds.iter().filter(|&&t| self.score >= t).count() as u32
    }

    pub fn level_start(&self) -> u32 {
        match self.level() {
            0 => 0,
            1 => 25,
            2 => 75,
            3 => 150,
            4 => 300,
            _ => 500,
        }
    }

    pub fn level_target(&self) -> u32 {
        match self.level() {
            0 => 25,
            1 => 75,
            2 => 150,
            3 => 300,
            4 => 500,
            _ => self.level_start().saturating_add(250),
        }
    }

    pub fn level_progress(&self) -> u32 {
        let start = self.level_start();
        let target = self.level_target();
        if target == start {
            return 100;
        }
        ((self.score.saturating_sub(start) * 100) / (target - start)).min(100)
    }

    pub fn first_answer_badge(&self) -> bool { self.correct >= 1 }
    pub fn sharp_eye_badge(&self) -> bool { self.correct >= 10 }
    pub fn expert_badge(&self) -> bool { self.correct >= 50 }
    pub fn streak_badge(&self) -> bool { self.best >= 10 }

    /// Record an answer. Returns the points earned, or `None` if this question
    /// was already answered. Every 5 in a row adds a bonus point.
    pub fn record(&mut self, seed: u64, correct: bool, level: Level) -> Option<u32> {
        if self.answered > 0 && seed == self.last_seed {
            return None;
        }
        self.last_seed = seed;
        self.answered += 1;
        if !correct {
            self.streak = 0;
            return Some(0);
        }
        self.correct += 1;
        self.streak += 1;
        self.best = self.best.max(self.streak);
        let points = level.points() + self.streak / 5;
        self.score += points;
        Some(points)
    }
}

// ---------- daily challenge ----------

/// How many clues the daily animal has; each one shown costs a point.
pub const DAILY_CLUES: usize = 6;

/// Days since 1 January 1970 (UTC). Everyone gets the same animal on the same day.
pub fn today() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86_400)
}

/// "6 December 2026" for a day number.
pub fn date_label(day: u64) -> String {
    // Howard Hinnant's days-to-civil-date algorithm.
    let z = day as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    const MONTHS: [&str; 12] = [
        "January", "February", "March", "April", "May", "June", "July", "August", "September", "October",
        "November", "December",
    ];
    format!("{d} {} {y}", MONTHS[(m - 1) as usize])
}

/// The animal for a given day. Every animal comes up once before any repeats.
pub fn daily_animal(day: u64) -> &'static Animal {
    let mut all: Vec<&'static Animal> = database::all().collect();
    let n = all.len() as u64;
    Rng::new((day / n) ^ 0xDA11_A111_A1).shuffle(&mut all);
    all[(day % n) as usize]
}

/// The daily clues, from vague to specific.
pub fn daily_clues(a: &Animal) -> Vec<Clue> {
    let mut group = article(a.taxonomy.group());
    if let Some(when) = a.history.lived {
        group.push_str(&format!(", extinct; it lived {when}"));
    }
    vec![
        size(a),
        body(a),
        clue("Diet", a.traits.diet.label()),
        lives_in(a),
        clue("Group", group),
        fact(a, 0).unwrap_or_else(|| moves(a)),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DailyStatus {
    Playing,
    Won,
    Lost,
}

/// Today's progress, stored in a cookie: "day.shown.status.guess~guess".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Daily {
    pub day: u64,
    /// Clues on show, from 1 to `DAILY_CLUES`.
    pub shown: usize,
    pub status: DailyStatus,
    /// Wrong guesses so far, as URL slugs.
    pub guesses: Vec<String>,
}

pub enum GuessResult {
    Correct { points: u32 },
    Wrong,
    /// Out of clues: the game is over.
    Lost,
    /// The game had already finished.
    Finished,
}

impl Daily {
    pub fn new(day: u64) -> Daily {
        Daily { day, shown: 1, status: DailyStatus::Playing, guesses: Vec::new() }
    }

    /// Today's state from the cookie; a cookie from another day starts afresh.
    pub fn parse(s: &str, today: u64) -> Daily {
        let parts: Vec<&str> = s.splitn(4, '.').collect();
        let parsed = (|| {
            let day: u64 = parts.first()?.parse().ok()?;
            let shown: usize = parts.get(1)?.parse().ok()?;
            let status = match *parts.get(2)? {
                "p" => DailyStatus::Playing,
                "w" => DailyStatus::Won,
                "l" => DailyStatus::Lost,
                _ => return None,
            };
            let guesses = parts
                .get(3)
                .map(|g| g.split('~').filter(|x| !x.is_empty()).map(str::to_string).collect())
                .unwrap_or_default();
            (day == today && (1..=DAILY_CLUES).contains(&shown)).then_some(Daily { day, shown, status, guesses })
        })();
        parsed.unwrap_or_else(|| Daily::new(today))
    }

    pub fn encode(&self) -> String {
        let s = match self.status {
            DailyStatus::Playing => "p",
            DailyStatus::Won => "w",
            DailyStatus::Lost => "l",
        };
        format!("{}.{}.{}.{}", self.day, self.shown, s, self.guesses.join("~"))
    }

    /// Points for solving it now: fewer clues used, more points.
    pub fn points(&self) -> u32 {
        (DAILY_CLUES + 1 - self.shown) as u32
    }

    /// Show one more clue, if any are left.
    pub fn reveal(&mut self) {
        if self.status == DailyStatus::Playing && self.shown < DAILY_CLUES {
            self.shown += 1;
        }
    }

    /// Guess an animal. A wrong guess reveals the next clue; a wrong guess
    /// with every clue showing ends the game.
    pub fn guess(&mut self, guessed: &Animal, guessed_slug: &str) -> GuessResult {
        if self.status != DailyStatus::Playing {
            return GuessResult::Finished;
        }
        if guessed.common_name == daily_animal(self.day).common_name {
            self.status = DailyStatus::Won;
            return GuessResult::Correct { points: self.points() };
        }
        if !self.guesses.iter().any(|g| g == guessed_slug) {
            self.guesses.push(guessed_slug.to_string());
        }
        if self.shown == DAILY_CLUES {
            self.status = DailyStatus::Lost;
            return GuessResult::Lost;
        }
        self.shown += 1;
        GuessResult::Wrong
    }
}

/// Days in a row the daily challenge was solved: "last_won.streak.best".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DailyStreak {
    pub last_won: u64,
    pub streak: u32,
    pub best: u32,
}

impl DailyStreak {
    pub fn parse(s: &str) -> DailyStreak {
        let n: Vec<u64> = s.split('.').filter_map(|x| x.parse().ok()).collect();
        match n[..] {
            [last_won, streak, best] => DailyStreak {
                last_won,
                streak: u32::try_from(streak).unwrap_or(0),
                best: u32::try_from(best).unwrap_or(0),
            },
            _ => DailyStreak::default(),
        }
    }

    pub fn encode(&self) -> String {
        format!("{}.{}.{}", self.last_won, self.streak, self.best)
    }

    pub fn win(&mut self, day: u64) {
        if self.streak > 0 && self.last_won == day {
            return;
        }
        self.streak = if self.streak > 0 && self.last_won + 1 == day { self.streak + 1 } else { 1 };
        self.last_won = day;
        self.best = self.best.max(self.streak);
    }

    /// The streak as of `today`: it's broken once a whole day is missed.
    pub fn current(&self, today: u64) -> u32 {
        if self.streak > 0 && self.last_won + 1 >= today { self.streak } else { 0 }
    }
}

// ---------- tests ----------

#[cfg(test)]
mod tests {
    use super::*;

    fn test_icon(a: &Animal) -> &'static str {
        // Give every animal its own picture except the first two, which share one.
        if database::all().take(2).any(|b| b.common_name == a.common_name) { "shared" } else { a.common_name }
    }

    #[test]
    fn same_seed_same_question() {
        for level in Level::ALL {
            for kind in Kind::ALL {
                let a = question(42, level, kind, test_icon, &[]);
                let b = question(42, level, kind, test_icon, &[]);
                assert_eq!(a.answer.common_name, b.answer.common_name);
                let names = |q: &Question| q.options.iter().map(|o| o.common_name).collect::<Vec<_>>();
                assert_eq!(names(&a), names(&b));
            }
        }
    }

    #[test]
    fn questions_are_well_formed() {
        for seed in 0..300 {
            for level in Level::ALL {
                for kind in Kind::ALL {
                    let q = question(seed, level, kind, test_icon, &[]);
                    assert_eq!(q.options.len(), level.choices(), "seed {seed} {level:?}");
                    assert_eq!(q.options.iter().filter(|o| o.common_name == q.answer.common_name).count(), 1);
                    let mut names: Vec<_> = q.options.iter().map(|o| o.common_name).collect();
                    names.sort();
                    names.dedup();
                    assert_eq!(names.len(), level.choices(), "duplicate choice");
                    if level == Level::Easy {
                        let mut groups: Vec<_> = q.options.iter().map(|o| o.taxonomy.group()).collect();
                        groups.sort();
                        groups.dedup();
                        assert_eq!(groups.len(), 3, "easy choices should all be different groups");
                    }
                    if kind == Kind::Silhouette {
                        assert_ne!(test_icon(q.answer), "shared", "an animal with a shared icon was used");
                    }
                }
            }
        }
    }

    #[test]
    fn study_list_limits_the_answers() {
        let list: Vec<&'static Animal> =
            ["Lion", "Barn owl"].iter().map(|n| database::find(n).unwrap()).collect();
        for seed in 0..100 {
            let q = question(seed, Level::Hard, Kind::Traits, test_icon, &list);
            assert!(list.iter().any(|a| a.common_name == q.answer.common_name));
            assert_eq!(q.options.len(), Level::Hard.choices());
        }
    }

    #[test]
    fn clues_never_name_the_answer() {
        for a in database::all() {
            for level in Level::ALL {
                for pick in 0..4 {
                    let all = clues(a, level, Kind::Traits, pick).into_iter().chain(daily_clues(a));
                    for c in all {
                        let text = c.text.to_lowercase();
                        assert!(!text.contains(&a.common_name.to_lowercase()), "{}: {}", a.common_name, c.text);
                        assert!(!text.contains(&a.taxonomy.genus.to_lowercase()), "{}: {}", a.common_name, c.text);
                    }
                }
            }
        }
    }

    #[test]
    fn redaction_hides_names_and_plurals_only() {
        let wolf = database::find("Dog").unwrap();
        let word = wolf.common_name.split(' ').next_back().unwrap().to_lowercase();
        let out = redact(&format!("Most {word}s live in packs; {word} pups"), wolf);
        assert!(!out.to_lowercase().contains(&word), "{out}");
        assert!(out.contains("live in packs"));
    }

    #[test]
    fn stats_score_streaks_and_ignore_replays() {
        let mut s = Stats::default();
        assert_eq!(s.record(1, true, Level::Hard), Some(3));
        assert_eq!(s.record(1, true, Level::Hard), None, "replayed answer scored twice");
        for seed in 2..=5 {
            s.record(seed, true, Level::Easy);
        }
        // The 5th in a row earns a bonus point.
        assert_eq!(s.streak, 5);
        assert_eq!(s.score, 3 + 1 + 1 + 1 + 2);
        assert_eq!(s.record(6, false, Level::Easy), Some(0));
        assert_eq!((s.streak, s.best, s.answered, s.correct, s.accuracy()), (0, 5, 6, 5, 83));
        assert_eq!(Stats::parse(&s.encode()), s);
        assert_eq!(Stats::parse("garbage"), Stats::default());
    }

    #[test]
    fn stats_gamification_ranks_and_badges() {
        let s = Stats { score: 50, streak: 12, best: 12, answered: 20, correct: 12, last_seed: 1 };
        assert_eq!((s.level(), s.rank_name()), (1, "Curious Explorer"));
        assert_eq!(s.level_start(), 25);
        assert_eq!(s.level_target(), 75);
        assert_eq!(s.level_progress(), 50);
        assert!(s.first_answer_badge());
        assert!(s.sharp_eye_badge());
        assert!(s.streak_badge());
        assert!(!Stats::default().expert_badge());
    }

    #[test]
    fn daily_animal_cycles_through_everyone() {
        let n = database::all().count() as u64;
        let mut seen: Vec<_> = (0..n).map(|d| daily_animal(20_000 * n + d).common_name).collect();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len() as u64, n);
        assert_eq!(daily_clues(daily_animal(5)).len(), DAILY_CLUES);
    }

    #[test]
    fn daily_game_rules() {
        let day = 20_000;
        let answer = daily_animal(day);
        let wrong = database::all().find(|a| a.common_name != answer.common_name).unwrap();

        let mut d = Daily::new(day);
        assert!(matches!(d.guess(wrong, "wrong"), GuessResult::Wrong));
        assert_eq!(d.shown, 2);
        d.reveal();
        assert!(matches!(d.guess(answer, "right"), GuessResult::Correct { points: 4 }));
        assert!(matches!(d.guess(answer, "right"), GuessResult::Finished));
        assert_eq!(Daily::parse(&d.encode(), day), d);
        assert_eq!(Daily::parse(&d.encode(), day + 1), Daily::new(day + 1), "a new day starts afresh");

        let mut d = Daily::new(day);
        for _ in 1..DAILY_CLUES {
            assert!(matches!(d.guess(wrong, "wrong"), GuessResult::Wrong));
        }
        assert!(matches!(d.guess(wrong, "wrong"), GuessResult::Lost));
        assert_eq!(d.guesses, vec!["wrong"], "repeat guesses are listed once");
    }

    #[test]
    fn daily_streak_counts_consecutive_days() {
        let mut s = DailyStreak::default();
        s.win(10);
        s.win(10);
        s.win(11);
        assert_eq!((s.streak, s.current(12), s.current(13)), (2, 2, 0));
        s.win(14);
        assert_eq!((s.streak, s.best), (1, 2));
        assert_eq!(DailyStreak::parse(&s.encode()), s);
    }

    #[test]
    fn dates() {
        assert_eq!(date_label(0), "1 January 1970");
        assert_eq!(date_label(20_428), "6 December 2025");
        assert_eq!(date_label(19_782), "29 February 2024");
        assert_eq!(date_label(20_793), "6 December 2026");
    }
}
