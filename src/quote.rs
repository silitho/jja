//
// jja: swiss army knife for chess file formats
// src/quote.rs: Chess Quotes
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
//   Based in part upon LiChess' lila/modules/quote/src/main/Quote.scala
//   which is licensed with
//   GNU Affero General Public License 3 or any later version.
//
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::borrow::Cow;

use rand::Rng;

use hyphenation::{Language, Load, Standard};
use textwrap::{wrap, Options, WordSplitter};

/// The `quote` module provides a function to print a random quote related to chess.
///
/// # Functions
///
/// * `print_quote()` - Prints a random quote from a predefined list of chess-related quotes.
///
/// # Constants
///
/// * `QUOTE_MAX: usize` - The number of quotes in the predefined list.
/// * `QUOTE: [(&str, &str); QUOTE_MAX]` - An array containing tuples of quotes and their respective authors.

/// Prints a random quote from a predefined list of chess-related quotes.
/// The quote is formatted with a maximum line width of 72 characters.
pub fn print_quote() {
    let (quote, author) = QUOTE[rand::thread_rng().gen_range(0..QUOTE_MAX)];
    for line in wrap_text(quote, 72).into_iter() {
        println!("{}", line);
    }
    println!("\t-- {}", author);
}

/// Wraps the given text to fit within the specified line width.
///
/// This function uses the English US hyphenation dictionary to split
/// words across lines when necessary. The returned value is a Vec of
/// Cow<'a, str> where each entry represents a single line of wrapped
/// text.
///
/// # Arguments
///
/// * text - The input text to wrap
/// * width - The maximum line width for the wrapped text
///
/// # Returns
///
/// A Vec<Cow<'a, str>> containing the wrapped lines.
pub fn wrap_text<'a>(text: &'a str, width: usize) -> Vec<Cow<'a, str>> {
    let dictionary = Standard::from_embedded(Language::EnglishUS).unwrap();
    let options = Options::new(width).word_splitter(WordSplitter::Hyphenation(dictionary));

    wrap(text, &options)
}

// The maximum number of quotes in the predefined list.
const QUOTE_MAX: usize = 554;

// An array containing tuples of quotes and their respective authors.
const QUOTE: [(&str, &str); QUOTE_MAX] = [
    (
        r#"When you see a good move, look for a better one."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"Nothing excites jaded Grandmasters more than a theoretical novelty."#,
        r#"Dominic Lawson"#,
    ),
    (r#"The Pin is mightier than the sword."#, r#"Fred Reinfeld"#),
    (
        r#"We cannot resist the fascination of sacrifice, since a passion for sacrifices is part of a chess player’s nature."#,
        r#"Rudolf Spielman"#,
    ),
    (
        r#"All I want to do, ever, is just play chess."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"A win by an unsound combination, however showy, fills me with artistic horror."#,
        r#"Wilhelm Steinitz"#,
    ),
    (
        r#"The chessboard is the world, the pieces are the phenomena of the Universe, the rules of the game are what we call the laws of Nature and the player on the other side is hidden from us."#,
        r#"Thomas Huxley"#,
    ),
    (
        r#"Adequate compensation for a sacrifice is having a sound combination leading to a winning position; adequate compensation for a blunder is having your opponent snatch defeat from the jaws of victory."#,
        r#"Bruce A. Moon"#,
    ),
    (
        r#"Strategy requires thought, tactics require observation."#,
        r#"Max Euwe"#,
    ),
    (
        r#"I don’t believe in psychology. I believe in good moves."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Modern chess is too much concerned with things like pawn structure. Forget it, checkmate ends the game."#,
        r#"Nigel Short"#,
    ),
    (
        r#"Life is a kind of chess, with struggle, competition, good and ill events."#,
        r#"Benjamin Franklin"#,
    ),
    (
        r#"Even the laziest king flees wildly in the face of a double check!"#,
        r#"Aron Nimzowitsch"#,
    ),
    (
        r#"Combinations have always been the most intriguing aspect of chess.  The masters look for them, the public applauds them, the critics praise them. It is because combinations are possible that chess is more than a lifeless mathematical exercise. They are the poetry of the game; they are to chess what melody is to music. They represent the triumph of mind over matter."#,
        r#"Reuben Fine"#,
    ),
    (
        r#"Chess is a fairy tale of 1001 blunders."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"Chess is no whit inferior to the violin, and we have a large number of professional violinists."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"Only the player with the initiative has the right to attack."#,
        r#"Wilhelm Steinitz"#,
    ),
    (
        r#"The winner of the game is the player who makes the next-to-last mistake."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"Your body has to be in top condition. Your chess deteriorates as your body does. You can’t separate body from mind."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Of chess it has been said that life is not long enough for it, but that is the fault of life, not chess."#,
        r#"William Ewart Napier"#,
    ),
    (
        r#"I have added these principles to the law: get the Knights into action before both Bishops are developed."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"Life is like a game of chess, changing with each move."#,
        r#"Chinese proverb"#,
    ),
    (
        r#"You cannot play at chess if you are kind-hearted."#,
        r#"French proverb"#,
    ),
    (
        r#"It’s just you and your opponent at the board and you’re trying to prove something."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"It is the aim of the modern school, not to treat every position according to one general law, but according to the principle inherent in the position."#,
        r#"Richard Reti"#,
    ),
    (
        r#"The pawns are the soul of the game."#,
        r#"François-André Danican Philidor"#,
    ),
    (
        r#"In order to improve your game, you must study the endgame before everything else, for whereas the endings can be studied and mastered by themselves, the middlegame and the opening must be studied in relation to the endgame."#,
        r#"Jose Raul Capablanca"#,
    ),
    (
        r#"Without error there can be no brilliancy."#,
        r#"Emanuel Lasker"#,
    ),
    (r#"Chess is like war on a board."#, r#"Bobby Fischer"#),
    (
        r#"Chess is played with the mind and not with the hands!"#,
        r#"Renaud and Kahn"#,
    ),
    (r#"Chess is mental torture."#, r#"Garry Kasparov"#),
    (
        r#"Many have become chess masters, no one has become the master of chess."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"The most important feature of the chess position is the activity of the pieces. This is absolutely fundamental in all phases of the game: Opening, Middlegame and especially Endgame. The primary constraint on a piece’s activity is the pawn structure."#,
        r#"Michael Stean"#,
    ),
    (
        r#"You have to have the fighting spirit. You have to force moves and take chances."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Could we look into the head of a chess player, we should see there a whole world of feelings, images, ideas, emotion and passion."#,
        r#"Alfred Binet"#,
    ),
    (
        r#"Openings teach you openings. Endgames teach you chess!"#,
        r#"Stephan Gerzadowicz"#,
    ),
    (
        r#"My style is somewhere between that of Tal and Petrosian."#,
        r#"Reshevsky"#,
    ),
    (
        r#"Play the opening like a book, the middlegame like a magician, and the endgame like a machine."#,
        r#"Spielmann"#,
    ),
    (
        r#"That’s what chess is all about. One day you give your opponent a lesson, the next day he gives you one."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Some part of a mistake is always correct."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"Methodical thinking is of more use in chess than inspiration."#,
        r#"C. J. S. Purdy"#,
    ),
    (r#"When in doubt... play chess!"#, r#"Tevis"#),
    (
        r#"Who is your opponent tonight, tonight I am playing against the black pieces."#,
        r#"Akiba Rubinstein"#,
    ),
    (
        r#"I like the moment when I break a man’s ego."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Excellence at chess is one mark of a scheming mind."#,
        r#"Sir Arthur Conan Doyle"#,
    ),
    (
        r#"A bad day of chess is better than any good day at work."#,
        r#"Anonymous"#,
    ),
    (r#"Chess is the art of analysis."#, r#"Mikhail Botvinnik"#),
    (
        r#"The mistakes are there, waiting to be made."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"After black’s reply to 1.e4 with 1..e5, leaves him always trying to get into the game."#,
        r#"Howard Staunton"#,
    ),
    (r#"A player surprised is half beaten."#, r#"Proverb"#),
    (
        r#"A passed pawn increases in strength as the number of pieces on the board diminishes."#,
        r#"Capablanca"#,
    ),
    (
        r#"The essence of chess is thinking about what chess is."#,
        r#"David Bronstein"#,
    ),
    (
        r#"I am the best player in the world and I am here to prove it."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Chess is a forcing house where the fruits of character can ripen more fully than in life."#,
        r#"Edward Morgan Foster"#,
    ),
    (
        r#"Half the variations which are calculated in a tournament game turn out to be completely superfluous. Unfortunately, no one knows in advance which half."#,
        r#"Jan Timman"#,
    ),
    (
        r#"Good positions don’t win games, good moves do."#,
        r#"Gerald Abrahams"#,
    ),
    (
        r#"If I win a tournament, I win it by myself.  I do the playing. Nobody helps me."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"What would chess be without silly mistakes?"#,
        r#"Kurt Richter"#,
    ),
    (
        r#"Before the endgame, the Gods have placed the middle game."#,
        r#"Siegbert Tarrasch"#,
    ),
    (r#"Chess was Capablanca’s mother tongue."#, r#"Reti"#),
    (
        r#"Alekhine is a poet who creates a work of art out of something that would hardly inspire another man to send home a picture post card."#,
        r#"Max Euwe"#,
    ),
    (
        r#"During a chess competition a chess master should be a combination of a beast of prey and a monk."#,
        r#"Alexander Alekhine"#,
    ),
    (
        r#"No one ever won a game by resigning."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"The defensive power of a pinned piece is only imaginary."#,
        r#"Aron Nimzowitsch"#,
    ),
    (
        r#"When the chess game is over, the pawn and the king go back to the same box."#,
        r#"Irish saying"#,
    ),
    (
        r#"A strong memory, concentration, imagination, and a strong will is required to become a great chess player."#,
        r#"Bobby Fischer"#,
    ),
    (r#"Every chess master was once a beginner."#, r#"Chernev"#),
    (
        r#"One doesn’t have to play well, it’s enough to play better than your opponent."#,
        r#"Siegbert Tarrasch"#,
    ),
    (r#"Chess is above all, a fight!"#, r#"Emanuel Lasker"#),
    (
        r#"Discovered check is the dive bomber of the chessboard."#,
        r#"Reuben Fine"#,
    ),
    (
        r#"I know people who have all the will in the world, but still can’t play good chess."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"A chess game is a dialogue, a conversation between a player and his opponent. Each move by the opponent may contain threats or be a blunder, but a player cannot defend against threats or take advantage of blunders if he does not first ask himself: What is my opponent planning after each move?"#,
        r#"Bruce A. Moon"#,
    ),
    (
        r#"The hardest game to win is a won game."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"The most powerful weapon in chess is to have the next move."#,
        r#"David Bronstein"#,
    ),
    (
        r#"He who fears an isolated queen’s pawn should give up chess."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"Different people feel differently about resigning."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Chess is not like life... it has rules!"#,
        r#"Mark Pasternak"#,
    ),
    (
        r#"It’s always better to sacrifice your opponent’s men."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"To avoid losing a piece, many a person has lost the game."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"All that matters on the chessboard is good moves."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Help your pieces so they can help you."#,
        r#"Paul Morphy"#,
    ),
    (
        r#"In a gambit you give up a pawn for the sake of getting a lost game."#,
        r#"Samuel Standige Boden"#,
    ),
    (
        r#"It is not enough to be a good player... you must also play well."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"A sacrifice is best refuted by accepting it."#,
        r#"Wilhelm Steinitz"#,
    ),
    (
        r#"Tactics flow from a superior position."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Later, I began to succeed in decisive games. Perhaps because I realized a very simple truth: not only was I worried, but also my opponent."#,
        r#"Mikhail Tal"#,
    ),
    (r#"Chess is life."#, r#"Bobby Fischer"#),
    (r#"Chess is a beautiful mistress."#, r#"Bent Larsen"#),
    (
        r#"Some sacrifices are sound; the rest are mine."#,
        r#"Mikhail Tal"#,
    ),
    (r#"Best by test: 1. e4."#, r#"Bobby Fischer"#),
    (
        r#"A bad plan is better than none at all."#,
        r#"Frank Marshall"#,
    ),
    (
        r#"Chess books should be used as we use glasses: to assist the sight, although some players make use of them as if they thought they conferred sight."#,
        r#"Jose Raul Capablanca"#,
    ),
    (
        r#"There are two types of sacrifices: correct ones and mine."#,
        r#"Mikhail Tal"#,
    ),
    (
        r#"Morphy was probably the greatest genius of them all."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"My opponents make good moves too. Sometimes I don’t take these things into consideration."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"The combination player thinks forward; he starts from the given position, and tries the forceful moves in his mind."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"A chess game is divided into three stages: the first, when you hope you have the advantage, the second when you believe you have an advantage, and the third... when you know you’re going to lose!"#,
        r#"Savielly Tartakower"#,
    ),
    (r#"Chess demands total concentration."#, r#"Bobby Fischer"#),
    (
        r#"Chess, like love, like music, has the power to make people happy."#,
        r#"Siegbert Tarrasch"#,
    ),
    (r#"All my games are real."#, r#"Bobby Fischer"#),
    (
        r#"Chess is everything: art, science and sport."#,
        r#"Anatoly Karpov"#,
    ),
    (
        r#"Chess is the art which expresses the science of logic."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"Not all artists are chess players, but all chess players are artists."#,
        r#"Marcel Duchamp"#,
    ),
    (r#"Chess is imagination."#, r#"David Bronstein"#),
    (
        r#"Chess is thirty to forty percent psychology. You don’t have this when you play a computer. I can’t confuse it."#,
        r#"Judith Polgar"#,
    ),
    (
        r#"On the chessboard, lies and hypocrisy do not survive long."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"Chess is war over the board. The object is to crush the opponents mind."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"The passed pawn is a criminal, who should be kept under lock and key.  Mild measures, such as police surveillance, are not sufficient."#,
        r#"Aron Nimzowitsch"#,
    ),
    (
        r#"Chess holds its master in its own bonds, shackling the mind and brain so that the inner freedom of the very strongest must suffer."#,
        r#"Albert Einstein"#,
    ),
    (
        r#"Human affairs are like a chess game: only those who do not take it seriously can be called good players."#,
        r#"Hung Tzu Ch’eng"#,
    ),
    (
        r#"The blunders are all there on the board, waiting to be made."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"Via the squares on the chessboard, the Indians explain the movement of time and the age, the higher influences which control the world and the ties which link chess with the human soul."#,
        r#"Al-Masudi"#,
    ),
    (
        r#"It is no time to be playing chess when the house is on fire."#,
        r#"Italian proverb"#,
    ),
    (
        r#"You sit at the board and suddenly your heart leaps. Your hand trembles to pick up the piece and move it.  But what chess teaches you is that you must sit there calmly and think about whether it’s really a good idea and whether there are other better ideas."#,
        r#"Stanley Kubrick"#,
    ),
    (
        r#"Daring ideas are like chess men moved forward. They may be beaten, but they may start a winning game."#,
        r#"Johann Wolfgang von Goethe"#,
    ),
    (
        r#"Of all my Russian books, The Defense contains and diffuses the greatest ’warmth’ which may seem odd seeing how supremely abstract chess is supposed to be."#,
        r#"Vladimir Nabokov"#,
    ),
    (
        r#"For surely of all the drugs in the world, chess must be the most permanently pleasurable."#,
        r#"Assiac"#,
    ),
    (
        r#"A thorough understanding of the typical mating continuations makes the most complicated sacrificial combinations leading up to them not only not difficult, but almost a matter of course."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"Chess problems demand from the composer the same virtues that characterize all worthwhile art: originality, invention, conciseness, harmony, complexity, and splendid insincerity."#,
        r#"Vladimir Nabokov"#,
    ),
    (
        r#"Personally, I rather look forward to a computer program winning the world chess Championship. Humanity needs a lesson in humility."#,
        r#"Richard Dawkins"#,
    ),
    (
        r#"The boy (then a 12 year old boy named Anatoly Karpov) doesn’t have a clue about chess, and there’s no future at all for him in this profession."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"As one by one I mowed them down, my superiority soon became apparent."#,
        r#"Jose Capablanca"#,
    ),
    (
        r#"Though most people love to look at the games of the great attacking masters, some of the most successful players in history have been the quiet positional players. They slowly grind you down by taking away your space, tying up your pieces, and leaving you with virtually nothing to do!"#,
        r#"Yasser Seirawan"#,
    ),
    (
        r#"Chess is ruthless; you’ve got to be prepared to kill people."#,
        r#"Nigel Short"#,
    ),
    (
        r#"There must have been a time when men were demigods, or they could not have invented chess."#,
        r#"Gustav Schenk"#,
    ),
    (
        r#"Chess is really ninety nine percent calculation."#,
        r#"Soltis"#,
    ),
    (r#"Chess is the gymnasium of the mind."#, r#"Blaise Pascal"#),
    (
        r#"The game of chess is not merely an idle amusement; several very valuable qualities of the mind are to be acquired and strengthened by it, so as to become habits ready on all occasions; for life is a kind of chess."#,
        r#"Benjamin Franklin"#,
    ),
    (
        r#"Winning isn’t everything... but losing is nothing."#,
        r#"Mednis"#,
    ),
    (
        r#"Look at Garry Kasparov. After he loses, invariably he wins the next game. He just kills the next guy. That’s something that we have to learn to be able to do."#,
        r#"Maurice Ashley"#,
    ),
    (
        r#"There just isn’t enough televised chess."#,
        r#"David Letterman"#,
    ),
    (
        r#"Avoid the crowd. Do your own thinking independently. Be the chess player, not the chess piece."#,
        r#"Ralph Charell"#,
    ),
    (
        r#"Chess is a terrible game. If you have no center, your opponent has a freer position. If you do have a center, then you really have something to worry about!"#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"Any material change in a position must come about by mate, a capture, or a pawn promotion."#,
        r#"Purdy"#,
    ),
    (
        r#"We don’t really know how the game was invented, though there are suspicions. As soon as we discover the culprits, we’ll let you know."#,
        r#"Bruce Pandolfini"#,
    ),
    (
        r#"The battle for the ultimate truth will never be won.  And that’s why chess is so fascinating."#,
        r#"Hans Kmoch"#,
    ),
    (
        r#"I am still a victim of chess. It has all the beauty of art and much more. It cannot be commercialized. Chess is much purer than art in its social position."#,
        r#"Marcel Duchamp"#,
    ),
    (
        r#"Blessed be the memory of him who gave the world this immortal game."#,
        r#"A. G. Gardiner"#,
    ),
    (
        r#"In the perfect chess combination as in a first-rate short story, the whole plot and counter-plot should lead up to a striking finale, the interest not being allayed until the very last moment."#,
        r#"Yates and Winter"#,
    ),
    (r#"Castle early and often."#, r#"Rob Sillars"#),
    (
        r#"I believe that chess possesses a magic that is also a help in advanced age. A rheumatic knee is forgotten during a game of chess and other events can seem quite unimportant in comparison with a catastrophe on the chessboard."#,
        r#"Vlastimil Hort"#,
    ),
    (
        r#"Chess is a more highly symbolic game, but the aggressions are therefore even more frankly represented in the play. It probably began as a war game; that is, the representation of a miniature battle between the forces of two kingdoms."#,
        r#"Karl Meninger"#,
    ),
    (
        r#"No chess Grandmaster is normal; they only differ in the extent of their madness."#,
        r#"Viktor Korchnoi"#,
    ),
    (r#"Chess is 99 percent tactics."#, r#"Teichmann"#),
    (r#"I’d rather have a pawn than a finger."#, r#"Reuben Fine"#),
    (
        r#"Chess mastery essentially consists of analyzing."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"If your opponent cannot do anything active, then don’t rush the position; instead you should let him sit there, suffer, and beg you for a draw."#,
        r#"Jeremy Silman"#,
    ),
    (
        r#"The chess pieces are the block alphabet which shapes thoughts; and these thoughts, although making a visual design on the chessboard, express their beauty abstractly, like a poem."#,
        r#"Marcel Duchamp"#,
    ),
    (
        r#"Examine moves that smite! A good eye for smites is far more important than a knowledge of strategical principles."#,
        r#"Purdy"#,
    ),
    (r#"Chess is like life."#, r#"Boris Spassky"#),
    (
        r#"If your opponent offers you a draw, try to work out why he thinks he’s worse off."#,
        r#"Nigel Short"#,
    ),
    (
        r#"Chess teaches you to control the initial excitement you feel when you see something that looks good and it trains you to think objectively when you’re in trouble."#,
        r#"Stanley Kubrick"#,
    ),
    (
        r#"Let the perfectionist play postal."#,
        r#"Yasser Seirawan"#,
    ),
    (
        r#"If chess is a science, it’s a most inexact one. If chess is an art, it is too exacting to be seen as one. If chess is a sport, it’s too esoteric. If chess is a game, it’s too demanding to be just a game. If chess is a mistress, she’s a demanding one. If chess is a passion, it’s a rewarding one. If chess is life, it’s a sad one."#,
        r#"Anonymous"#,
    ),
    (
        r#"Chess is a foolish expedient for making idle people believe they are doing something very clever when they are only wasting their time."#,
        r#"George Bernard Shaw"#,
    ),
    (
        r#"You must take your opponent into a deep dark forest where 2+2=5, and the path leading out is only wide enough for one."#,
        r#"Mikhail Tal"#,
    ),
    (
        r#"I feel as if I were a piece in a game of chess, when my opponent says of it: That piece cannot be moved."#,
        r#"Soren Kierkegaard"#,
    ),
    (
        r#"When your house is on fire, you can't be bothered with the neighbors.  Or, as we say in chess, if your king is under attack you don’t worry about losing a pawn on the queen’s side."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Man is a frivolous, a specious creature, and like a chess player, cares more for the process of attaining his goal than for the goal itself."#,
        r#"Dostoyevsky"#,
    ),
    (
        r#"When asked, -How is that you pick better moves than your opponents?, I responded: I’m very glad you asked me that, because, as it happens, there is a very simple answer. I think up my own moves, and I make my opponent think up his."#,
        r#"Alexander Alekhine"#,
    ),
    (
        r#"Mistrust is the most necessary characteristic of the chess player."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"What is the object of playing a gambit opening?... To acquire a reputation of being a dashing player at the cost of losing a game."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"Pawns; they are the soul of this game, they alone form the attack and defense."#,
        r#"François-André Danican Philidor"#,
    ),
    (
        r#"In chess, at least, the brave inherit the earth."#,
        r#"Edmar Mednis"#,
    ),
    (
        r#"There are two classes of men; those who are content to yield to circumstances and who play whist; those who aim to control circumstances, and who play chess."#,
        r#"Mortimer Collins"#,
    ),
    (
        r#"The tactician must know what to do whenever something needs doing; the strategist must know what to do when nothing needs doing."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"All chess players should have a hobby."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"I played chess with him and would have beaten him sometimes only he always took back his last move, and ran the game out differently."#,
        r#"Mark Twain"#,
    ),
    (
        r#"The tactician knows what to do when there is something to do; whereas the strategian knows what to do when there is nothing to do."#,
        r#"Gerald Abrahams"#,
    ),
    (
        r#"In chess, just as in life, today’s bliss may be tomorrow’s poison."#,
        r#"Assaic"#,
    ),
    (
        r#"You may learn much more from a game you lose than from a game you win. You will have to lose hundreds of games before becoming a good player."#,
        r#"Jose Raul Capablanca"#,
    ),
    (
        r#"The way he plays chess demonstrates a man’s whole nature."#,
        r#"Stanley Ellin"#,
    ),
    (
        r#"You can only get good at chess if you love the game."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"A man that will take back a move at chess will pick a pocket."#,
        r#"Richard Fenton"#,
    ),
    (
        r#"Whoever sees no other aim in the game than that of giving checkmate to one’s opponent will never become a good chess player."#,
        r#"Euwe"#,
    ),
    (
        r#"In blitz, the Knight is stronger than the Bishop."#,
        r#"Vlastimil Hort"#,
    ),
    (
        r#"Chess is a fighting game which is purely intellectual and includes chance."#,
        r#"Richard Reti"#,
    ),
    (
        r#"Chess is a sea in which a gnat may drink and an elephant may bathe."#,
        r#"Hindu proverb"#,
    ),
    (
        r#"Pawn endings are to chess what putting is to golf."#,
        r#"Cecil Purdy"#,
    ),
    (
        r#"Chess opens and enriches your mind."#,
        r#"Saudin Robovic"#,
    ),
    (
        r#"The isolated pawn casts gloom over the entire chessboard."#,
        r#"Aron Nimzowitsch"#,
    ),
    (
        r#"For me, chess is life and every game is like a new life. Every chess player gets to live many lives in one lifetime."#,
        r#"Eduard Gufeld"#,
    ),
    (
        r#"Chess is a terrific way for kids to build self image and self esteem."#,
        r#"Saudin Robovic"#,
    ),
    (
        r#"If a ruler does not understand chess, how can he rule over a kingdom?"#,
        r#"King Khusros II"#,
    ),
    (r#"Chess is a cold bath for the mind."#, r#"Sir John Simon"#),
    (
        r#"Becoming successful at chess allows you to discover your own personality. That’s what I want for the kids I teach."#,
        r#"Saudin Robovic"#,
    ),
    (
        r#"Chess is so inspiring that I do not believe a good player is capable of having an evil thought during the game."#,
        r#"Wilhelm Steinitz"#,
    ),
    (
        r#"You are for me the queen on d8 and I am the pawn on d7!! "#,
        r#"GM Eduard Gufeld"#,
    ),
    (
        r#"By playing at chess then, we may learn: First: Foresight. Second: Circumspection. Third: Caution. And lastly, we learn by chess the habit of not being discouraged by present bad appearances in the state of our affairs, the habit of hoping for a favorable chance, and that of persevering in the secrets of resources."#,
        r#"Benjamin Franklin"#,
    ),
    (
        r#"I prefer to lose a really good game than to win a bad one."#,
        r#"David Levy"#,
    ),
    (
        r#"Capture of the adverse king is the ultimate but not the first object of the game."#,
        r#"William Steinitz"#,
    ),
    (
        r#"When I have white, I win because I am white; When I have black, I win because I am Bogolyubov."#,
        r#"Bogolyubov"#,
    ),
    (r#"Every pawn is a potential queen."#, r#"James Mason"#),
    (
        r#"Chess is in its essence a game, in its form an art, and in its execution a science."#,
        r#"Baron Tassilo"#,
    ),
    (
        r#"No price is too great for the scalp of the enemy king."#,
        r#"Koblentz"#,
    ),
    (
        r#"In life, as in chess, ones own pawns block ones way.  A mans very wealth, ease, leisure, children, books, which should help him to win, more often checkmate him."#,
        r#"Charles Buxton"#,
    ),
    (
        r#"Chess is a part of culture and if a culture is declining then chess too will decline."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"A good sacrifice is one that is not necessarily sound but leaves your opponent dazed and confused."#,
        r#"Rudolph Spielmann"#,
    ),
    (
        r#"Chess, like any creative activity, can exist only through the combined efforts of those who have creative talent, and those who have the ability to organize their creative work."#,
        r#"Mikhail Botvinnik"#,
    ),
    (r#"One bad move nullifies forty good ones."#, r#"Horowitz"#),
    (
        r#"Place the contents of the chess box in a hat, shake them up vigorously, pour them on the board from a height of two feet, and you get the style of Steinitz."#,
        r#"H. E. Bird"#,
    ),
    (
        r#"I have never in my life played the French Defence, which is the dullest of all openings."#,
        r#"Wilhelm Steinitz"#,
    ),
    (
        r#"Pawns are born free, yet they are everywhere in chains."#,
        r#"Rick Kennedy"#,
    ),
    (
        r#"It is not a move, even the best move that you must seek, but a realizable plan."#,
        r#"Eugene Znosko-Borovsky"#,
    ),
    (
        r#"Those who say they understand chess, understand nothing."#,
        r#"Robert Hübner"#,
    ),
    (
        r#"Good offense and good defense both begin with good development."#,
        r#"Bruce A. Moon"#,
    ),
    (
        r#"Botvinnik tried to take the mystery out of chess, always relating it to situations in ordinary life. He used to call chess a typical inexact problem similar to those which people are always having to solve in everyday life."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"A good player is always lucky."#,
        r#"Jose Raul Capablanca"#,
    ),
    (
        r#"The sign of a great master is his ability to win a won game quickly and painlessly."#,
        r#"Irving Chernev"#,
    ),
    (
        r#"One of these modest little moves may be more embarrassing to your opponent than the biggest threat."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"Live, lose, and learn, by observing your opponent how to win."#,
        r#"Amber Steenbock"#,
    ),
    (r#"The older I grow, the more I value pawns."#, r#"Keres"#),
    (
        r#"Everything is in a state of flux, and this includes the world of chess."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"The beauty of a move lies not in its appearance but in the thought behind it."#,
        r#"Aron Nimzowitsch"#,
    ),
    (
        r#"My God, Bobby Fischer plays so simply."#,
        r#"Alexei Suetin"#,
    ),
    (
        r#"You need not play well - just help your opponent to play badly."#,
        r#"Genrikh Chepukaitis"#,
    ),
    (
        r#"It is difficult to play against Einstein’s theory --on his first loss to Fischer."#,
        r#"Mikhail Tal"#,
    ),
    (
        r#"The only thing chess players have in common is chess."#,
        r#"Lodewijk Prins"#,
    ),
    (
        r#"Bobby just drops the pieces and they fall on the right squares."#,
        r#"Miguel Najdorf"#,
    ),
    (
        r#"We must make sure that chess will not be like a dead language, very interesting, but for a very small group."#,
        r#"Sytze Faber"#,
    ),
    (
        r#"The passion for playing chess is one of the most unaccountable in the world."#,
        r#"H.G. Wells"#,
    ),
    (
        r#"Chess is so interesting in itself, as not to need the view of gain to induce engaging in it; and thence it is never played for money."#,
        r#"Benjamin Franklin"#,
    ),
    (
        r#"The enormous mental resilience, without which no chess player can exist, was so much taken up by chess that he could never free his mind of this game."#,
        r#"Albert Einstein"#,
    ),
    (
        r#"Nowadays, when you’re not a Grandmaster at 14, you can forget about it."#,
        r#"Viswanathan Anand"#,
    ),
    (
        r#"Do you realize Fischer almost never has any bad pieces? He exchanges them, and the bad pieces remain with his opponents."#,
        r#"Yuri Balashov"#,
    ),
    (
        r#"It is always better to sacrifice your opponent’s men."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"In chess, as it is played by masters, chance is practically eliminated."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"You know you’re going to lose. Even when I was ahead I knew I was going to lose  --on playing against Fischer."#,
        r#"Andrew Soltis"#,
    ),
    (
        r#"I won’t play with you anymore. You have insulted my friend! --when an opponent cursed himself for a blunder."#,
        r#"Miguel Najdorf"#,
    ),
    (
        r#"You know, comrade Pachman, I don’t enjoy being a Minister, I would rather play chess like you."#,
        r#"Che Guevara"#,
    ),
    (
        r#"It began to feel as though you were playing against chess itself --on playing against Robert Fischer."#,
        r#"Walter Shipman"#,
    ),
    (
        r#"When you play Bobby, it is not a question if you win or lose.  It is a question if you survive."#,
        r#"Boris Spassky"#,
    ),
    (
        r#"When you absolutely don’t know what to do anymore, it is time to panic."#,
        r#"John van der Wiel"#,
    ),
    (r#"We like to think."#, r#"Garry Kasparov"#),
    (
        r#"Dazzling combinations are for the many, shifting wood is for the few."#,
        r#"Georg Kieninger"#,
    ),
    (
        r#"In complicated positions, Bobby Fischer hardly had to be afraid of anybody."#,
        r#"Paul Keres"#,
    ),
    (
        r#"It was clear to me that the vulnerable point of the American Grandmaster (Bobby Fischer) was in double-edged, hanging, irrational positions, where he often failed to find a win even in a won position."#,
        r#"Efim Geller"#,
    ),
    (
        r#"I love all positions. Give me a difficult positional game, I will play it.  But totally won positions, I cannot stand them."#,
        r#"Hein Donner"#,
    ),
    (
        r#"In Fischer’s hands, a slight theoretical advantage is as good a being a queen ahead."#,
        r#"Isaac Kashdan"#,
    ),
    (
        r#"Bobby Fischer’s current state of mind is indeed a tragedy. One of the worlds greatest chess players - the pride and sorrow of American chess."#,
        r#"Frank Brady"#,
    ),
    (
        r#"Fischer is an American chess tragedy on par with Morphy and Pillsbury."#,
        r#"Mig Greengard"#,
    ),
    (
        r#"Nonsense was the last thing Fischer was interested in, as far as chess was concerned."#,
        r#"Elie Agur"#,
    ),
    (
        r#"Fischer is the strongest player in the world. In fact, the strongest player who ever lived."#,
        r#"Larry Evans"#,
    ),
    (
        r#"If you aren’t afraid of Spassky, then I have removed the element of money."#,
        r#"Jim Slater"#,
    ),
    (
        r#"I guess a certain amount of temperament is expected of chess geniuses."#,
        r#"Ron Gross"#,
    ),
    (
        r#"Fischer sacrificed virtually everything most of us weakies (to use his term) value, respect, and cherish, for the sake of an artful, often beautiful board game, for the ambivalent privilege of being its greatest master."#,
        r#"Paul Kollar"#,
    ),
    (
        r#"Fischer chess play was always razor-sharp, rational and brilliant. One of the best ever."#,
        r#"Dave Regis"#,
    ),
    (
        r#"Fischer wanted to give the Russians a taste of their own medicine."#,
        r#"Larry Evans"#,
    ),
    (
        r#"With or without the title, Bobby Fischer was unquestionably the greatest player of his time."#,
        r#"Burt Hochberg"#,
    ),
    (
        r#"Fischer is completely natural. He plays no roles.  He’s like a child. Very, very simple."#,
        r#"Zita Rajcsanyi"#,
    ),
    (
        r#"Spassky will not be psyched out by Fischer."#,
        r#"Mike Goodall"#,
    ),
    (
        r#"Already at 15 years of age he was a Grandmaster, a record at that time, and his battle to reach the top was the background for all the major chess events of the 1960."#,
        r#"Tim Harding"#,
    ),
    (
        r#"Fischer, who may or may not be mad as a hatter, has every right to be horrified."#,
        r#"Jeremy Silman"#,
    ),
    (
        r#"When I asked Fischer why he had not played a certain move in our game, he replied: ‘Well, you laughed when I wrote it down!’"#,
        r#"Mikhail Tal"#,
    ),
    (
        r#"I look one move ahead... the best!"#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"Fischer prefers to enter chess history alone."#,
        r#"Miguel Najdorf"#,
    ),
    (
        r#"Bobby is the most misunderstood, misquoted celebrity walking the face of this earth."#,
        r#"Yasser Seirawan"#,
    ),
    (
        r#"When you don’t know what to play, wait for an idea to come into your opponent’s mind. You may be sure that idea will be wrong."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"There is no remorse like the remorse of chess."#,
        r#"H. G. Wells"#,
    ),
    (
        r#"By this measure (on the gap between Fischer & his contemporaries), I consider him the greatest world champion."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"By the beauty of his games, the clarity of his play, and the brilliance of his ideas, Fischer made himself an artist of the same stature as Brahms, Rembrandt, and Shakespeare."#,
        r#"David Levy"#,
    ),
    (
        r#"Chess is a terrible game. If you have no center, your opponent has a freer position. If you do have a center, then you really have something to worry about!"#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"Many chess players were surprised when after the game, Fischer quietly explained: ’I had already analyzed this possibility’ in a position which I thought was not possible to foresee from the opening."#,
        r#"Mikhail Tal"#,
    ),
    (
        r#"Suddenly it was obvious to me in my analysis I had missed what Fischer had found with the greatest of ease at the board."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"The king is a fighting piece. Use it!"#,
        r#"Wilhelm Steinitz"#,
    ),
    (
        r#"A thorough understanding of the typical mating continuations makes the most complicated sacrificial combinations leading up to them not only not difficult, but almost a matter of course."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"Bobby Fischer is the greatest chess genius of all time!"#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"The laws of chess do not permit a free choice: you have to move whether you like it or not."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"First-class players lose to second-class players because second-class players sometimes play a first-class game."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"Bobby is the finest chess player this country ever produced. His memory for the moves, his brilliance in dreaming up combinations, and his fierce determination to win are uncanny."#,
        r#"John Collins"#,
    ),
    (
        r#"After a bad opening, there is hope for the middle game. After a bad middle game, there is hope for the endgame. But once you are in the endgame, the moment of truth has arrived."#,
        r#"Edmar Mednis"#,
    ),
    (
        r#"Weak points or holes in the opponent’s position must be occupied by pieces not pawns."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"There is only one thing Fischer does in chess without pleasure: to lose!"#,
        r#"Boris Spassky"#,
    ),
    (
        r#"Bobby Fischer is the greatest chess player who has ever lived."#,
        r#"Ken Smith"#,
    ),
    (
        r#"Up to this point white has been following well-known analysis. But now he makes a fatal error: he begins to use his own head."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"Fischer was a master of clarity and a king of artful positioning. His opponents would see where he was going but were powerless to stop him."#,
        r#"Bruce Pandolfini"#,
    ),
    (
        r#"No other master has such a terrific will to win. At the board he radiates danger, and even the strongest opponents tend to freeze, like rabbits when they smell a panther. Even his weaknesses are dangerous."#,
        r#"Anonymous German Expert"#,
    ),
    (
        r#"White lost because he failed to remember the right continuation and had to think up the moves himself."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"Not only will I predict his triumph over Botvinnik, but I’ll go further and say that he’ll probably be the greatest chess player that ever lived."#,
        r#"John Collins"#,
    ),
    (
        r#"I consider Fischer to be one of the greatest opening experts ever."#,
        r#"Keith Hayward"#,
    ),
    (
        r#"I like to say that Bobby Fischer was the greatest player ever. But what made Fischer a genius was his ability to blend an American freshness and pragmatism with Russian ideas about strategy."#,
        r#"Bruce Pandolfini"#,
    ),
    (
        r#"At this time Fischer is simply a level above all the best chess players in the world."#,
        r#"John Jacobs"#,
    ),
    (
        r#"I have always a slight feeling of pity for the man who has no knowledge of chess."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"There’s never before been a chess player with such a thorough knowledge of the intricacies of the game and such an absolutely indomitable will to win. I think Bobby is the greatest player that ever lived."#,
        r#"Lisa Lane"#,
    ),
    (
        r#"He who takes the queen’s Knight’s pawn will sleep in the streets."#,
        r#"Anonymous"#,
    ),
    (
        r#"I had a toothache during the first game. In the second game I had a headache. In the third game it was an attack of rheumatism. In the fourth game, I wasn’t feeling well. And in the fifth game? Well, must one have to win every game?"#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"The stomach is an essential part of the chess master."#,
        r#"Bent Larsen"#,
    ),
    (
        r#"I’m not a materialistic person, in that, I don’t suffer the lack or loss of money.  The absence of worldly goods I don’t look back on. For chess is a way I can be as materialistic as I want without having to sell my soul "#,
        r#"Jamie Walter Adams"#,
    ),
    (
        r#"These are not pieces, they are men! For any man to walk into the line of fire will be one less man in your army to fight for you. Value every troop and use him wisely, throw him not to the dogs as he is there to serve his king."#,
        r#"Jamie Walter Adams"#,
    ),
    (
        r#"Chess isn’t a game of speed, it is a game of speech through actions."#,
        r#"Matthew Selman"#,
    ),
    (
        r#"Life like chess is about knowing to do the right move at the right time."#,
        r#"Kaleb Rivera"#,
    ),
    (r#"Come on Harry!"#, r#"Simon Williams"#),
    (
        r#"Some people think that if their opponent plays a beautiful game, it’s okay to lose. I don’t. You have to be merciless."#,
        r#"Magnus Carlsen"#,
    ),
    (
        r#"It's one of those types of positions where he has pieces on squares."#,
        r#"John ~ZugAddict~ Chernoff"#,
    ),
    (
        r#"On the bright side, I no longer have any more pieces to lose."#,
        r#"John ~ZugAddict~ Chernoff"#,
    ),
    (
        r#"Tactics... Tactics are your friends. But they are weird friends who do strange things."#,
        r#"John ~ZugAddict~ Chernoff"#,
    ),
    (
        r#"You can't take the pawn because then the other will queen. Like wonder twin powers"#,
        r#"John ~ZugAddict~ Chernoff"#,
    ),
    (
        r#"Most of the gods throw dice but Fate plays chess, and you don't find out until too late that he's been using two queens all along."#,
        r#"Terry Pratchett"#,
    ),
    (
        r#"Atomic is just like regular chess, except you're exploding, everything's exploding, and you're in bullet hell."#,
        r#"Unihedron 0"#,
    ),
    (
        r#"lichess is better, but it's free."#,
        r#"Thibault Duplessis"#,
    ),
    (
        r#"When you trade, the key concern is not always the value of the pieces being exchanged, but what’s left on the board."#,
        r#"Dan Heisman"#,
    ),
    (
        r#"I detest the endgame. A well-played game should be practically decided in the middlegame."#,
        r#"David Janowski"#,
    ),
    (
        r#"Many men, many styles; what is chess style but the intangible expression of the will to win."#,
        r#"Aron Nimzowitsch"#,
    ),
    (
        r#"Never play for the win, never play for the draw, just play chess!"#,
        r#"Alexander Khalifman"#,
    ),
    (
        r#"In chess, knowledge is a very transient thing. It changes so fast that even a single mouse-slip sometimes changes the evaluation."#,
        r#"Viswanathan Anand"#,
    ),
    (
        r#"Having good strategies in playing chess is often a good indication of being focused in life."#,
        r#"Martin Dansky"#,
    ),
    (
        r#"Chess is an infinitely complex game, which one can play in infinitely numerous and varied ways."#,
        r#"Vladimir Kramnik"#,
    ),
    (
        r#"Chess: It’s like alcohol. It’s a drug. I have to control it, or it could overwhelm me."#,
        r#"Charles Krauthammer"#,
    ),
    (
        r#"Drawing general conclusions about your main weaknesses can provide a great stimulus to further growth."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"The good thing in chess is that very often the best moves are the most beautiful ones. The beauty of logic."#,
        r#"Boris Gelfand"#,
    ),
    (
        r#"Any experienced player knows how a change in the character of the play influences your psychological mood."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Be a harsh critic of your own wins."#,
        r#"Vasilios Kotronias"#,
    ),
    (
        r#"Good players develop a tactical instinct, a sense of what is possible or likely and what is not worth calculating."#,
        r#"Sam Reshevsky"#,
    ),
    (
        r#"Lack of patience is probably the most common reason for losing a game, or drawing games that should have been won."#,
        r#"Bent Larsen"#,
    ),
    (
        r#"The scheme of a game is played on positional lines; the decision of it, as a rule, is effected by combinations."#,
        r#"Richard Reti"#,
    ),
    (
        r#"On the chessboard lies and hypocrisy do not last long."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"The single most important thing in life is to believe in yourself regardless of what everyone else says."#,
        r#"Hikaru Nakamura"#,
    ),
    (
        r#"Attackers may sometimes regret bad moves, but it is much worse to forever regret an opportunity you allowed to pass you by."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"My favorite victory is when it is not even clear where my opponent made a mistake."#,
        r#"Peter Leko"#,
    ),
    (r#"Win with grace, lose with dignity."#, r#"Susan Polgar"#),
    (
        r#"Pawns are such fascinating pieces, too...So small, almost insignificant, and yet--they can depose kings."#,
        r#"Lavie Tidhar"#,
    ),
    (
        r#"The move is there, but you must see it."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"The kings are an apt metaphor for human beings: utterly constrained by the rules of the game, defenseless against bombardment from all sides, able only to temporarily dodge disaster by moving one step in any direction."#,
        r#"Jennifer duBois"#,
    ),
    (
        r#"If chess is an art, Alekhine. If chess is a science, Capablanca. If chess is a struggle, Lasker. --on who he thought was the best player."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"Chess is a good mistress, but a bad master."#,
        r#"Gerald Abrahams"#,
    ),
    (
        r#"I often play a move I know how to refute."#,
        r#"Bent Larsen"#,
    ),
    (
        r#"First restrain, next blockade, lastly destroy."#,
        r#"Aron Nimzowitsch"#,
    ),
    (
        r#"If you don't know what to do, find your worst piece and look for a better square."#,
        r#"Gerard Schwarz"#,
    ),
    (
        r#"Players who balk at playing one-minute chess are failing to see the whole picture. They shouldn’t be worrying that they will make more mistakes – they should be rubbing their hands in glee at the thought of all the mistakes their opponents will make."#,
        r#"Hikaru Nakamura"#,
    ),
    (
        r#"A Chess game is divided into three stages: the first, when you hope you have the advantage, the second when you believe that you have an advantage, and the third ... when you know you're going to lose !"#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"A Queen's sacrifice, even when fairly obvious, always rejoices the heart of the chess-lover."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"A chess game, after all, is a fight in which all possible factors must be made use of, and in which a knowledge of the opponent's good and bad qualities is of the greatest importance."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"A chess player never has a heart attack in a good position."#,
        r#"Bent Larsen"#,
    ),
    (
        r#"A computer beat me in chess, but it was no match when it came to kickboxing."#,
        r#"Emo Phillips"#,
    ),
    (
        r#"A considerable role in the forming of my style was played by an early attraction to study composition."#,
        r#"Vasily Smyslov"#,
    ),
    (
        r#"A defeatist spirit must inevitably lead to disaster."#,
        r#"Eugene Znosko-Borovsky"#,
    ),
    (
        r#"A draw can be obtained not only by repeating moves, but also by one weak move."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"A draw may be the beautiful and logical result of fine attacks and parries; and the public ought to appreciate such games, in contrast, of course, to the fear-and-laziness draws."#,
        r#"Bent Larsen"#,
    ),
    (
        r#"A gambit never becomes sheer routine as long as you fear you may lose the king and pawn ending!"#,
        r#"Bent Larsen"#,
    ),
    (
        r#"A great chess player always has a very good memory."#,
        r#"Leonid Shamkovich"#,
    ),
    (
        r#"A knight ending is really a pawn ending."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"A male scorpion is stabbed to death after mating. In chess, the powerful queen often does the same to the king without giving him the satisfaction of a lover."#,
        r#"Gregor Piatigorsky"#,
    ),
    (
        r#"A pawn, when separated from his fellows, will seldom or never make a fortune."#,
        r#"Francois-Andre Danican Philidor"#,
    ),
    (
        r#"A plan is made for a few moves only, not for the whole game."#,
        r#"Rueben Fine"#,
    ),
    (
        r#"A player can sometimes afford the luxury of an inaccurate move, or even a definite error, in the opening or middlegame without necessarily obtaining a lost position. In the endgame ... an error can be decisive, and we are rarely presented with a second chance."#,
        r#"Paul Keres"#,
    ),
    (
        r#"A real sacrifice involves a radical change in the character of a game which cannot be effected without foresight, fantasy, and the willingness to risk."#,
        r#"Leonid Shamkovich"#,
    ),
    (
        r#"A sport, a struggle for results and a fight for prizes. I think that the discussion about "chess is science or chess is art" is already inappropriate. The purpose of modern chess is to reach a result."#,
        r#"Alexander Morozevich"#,
    ),
    (
        r#"A strong player requires only a few minutes of thought to get to the heart of the conflict. You see a solution immediately, and half an hour later merely convince yourself that your intuition has not deceived you."#,
        r#"David Bronstein"#,
    ),
    (
        r#"A win gives one a feeling of self-affirmation, and success - a feeling of self-expression, but only a sensible harmonization between these urges can bring really great achievements in chess."#,
        r#"Oleg Romanishin"#,
    ),
    (
        r#"Above all else, before playing in competitions a player must have regard to his health, for if he is suffering from ill-health he cannot hope for success. In this connection the best of all tonics is 15 to 20 days in the fresh air, in the country."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"According to such great attacking players as Bronstein and Tal, most combinations are inspired by the player's memories of earlier games."#,
        r#"Pal Benko"#,
    ),
    (
        r#"After I won the title, I was confronted with the real world. People do not behave naturally anymore – hypocrisy is everywhere."#,
        r#"Boris Spassky"#,
    ),
    (
        r#"After a great deal of discussion in Soviet literature about the correct definition of a combination, it was decided that from the point of view of a methodical approach it was best to settle on this definition - A combination is a forced variation with a sacrifice."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"Agreeing to draws in the middlegame, equal or otherwise, deprives you of the opportunity to practice playing endgames, and the endgame is probably where you need the most practice."#,
        r#"Pal Benko"#,
    ),
    (
        r#"All chess masters have on occasion played a magnificent game and then lost it by a stupid mistake, perhaps in time pressure and it may perhaps seem unjust that all their beautiful ideas get no other recognition than a zero on the tournament table."#,
        r#"Bent Larsen"#,
    ),
    (
        r#"All chess players know what a combination is. Whether one makes it oneself, or is its victim, or reads of it, it stands out from the rest of the game and stirs one's admiration."#,
        r#"Eugene Znosko-Borowski"#,
    ),
    (
        r#"All conceptions in the game of chess have a geometrical basis."#,
        r#"Eugene Znosko-Borowski"#,
    ),
    (
        r#"All lines of play which lead to the imprisonment of the bishop are on principle to be condemned. (on the closed Ruy Lopez)"#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"All that matters on the chessboard is good moves."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"All that now seems to stand between Nigel and the prospect of the world crown is the unfortunate fact that fate brought him into this world only two years after Kasparov."#,
        r#"(prophetic comment in 1987) - Garry Kasparov"#,
    ),
    (
        r#"Along with my retirement from chess analytical work seems to have gone too."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"Although the Knight is generally considered to be on a par with the Bishop in strength, the latter piece is somewhat stronger in the majority of cases in which they are opposed to each other."#,
        r#"Jose Capablanca"#,
    ),
    (
        r#"Amberley excelled at chess - a mark, Watson, of a scheming mind."#,
        r#"Sir Arthur Conan Doyle"#,
    ),
    (
        r#"Americans really don't know much about chess. But I think when I beat Spassky, that Americans will take a greater interest in chess. Americans like winners."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Among top grandmasters the Dutch is a rare defense, which is good reason to play it! It has not been studied very deeply by many opponents, and theory, based on a small number of 'reliable' games, must be rather unreliable."#,
        r#"Bent Larsen"#,
    ),
    (
        r#"An amusing fact: as far as I can recall, when playing the Ruy Lopez I have not yet once in my life had to face the Marshall Attack!"#,
        r#"Anatoly Karpov"#,
    ),
    (
        r#"An innovation need not be especially ingenious, but it must be well worked out."#,
        r#"Paul Keres"#,
    ),
    (
        r#"An isolated pawn spreads gloom all over the chessboard."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"Analysis is a glittering opportunity for training: it is just here that capacity for work, perseverance and stamina are cultivated, and these qualities are, in truth, as necessary to a chess player as a marathon runner."#,
        r#"Lev Polugaevsky"#,
    ),
    (
        r#"Analysis, if it is really carried out with a complete concentration of his powers, forms and completes a chess player."#,
        r#"Lev Polugaevsky"#,
    ),
    (
        r#"Anyone who wishes to learn how to play chess well must make himself or herself thoroughly conversant with the play in positions where the players have castled on opposite sides."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"Apart from direct mistakes, there is nothing more ruinous than routine play, the aim of which is mechanical development."#,
        r#"Alexei Suetin"#,
    ),
    (
        r#"As Rousseau could not compose without his cat beside him, so I cannot play chess without my king's bishop. In its absence the game to me is lifeless and void. The vitalizing factor is missing, and I can devise no plan of attack."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"As a chess player one has to be able to control one’s feelings, one has to be as cold as a machine."#,
        r#"Levon Aronian"#,
    ),
    (
        r#"As a rule, pawn endings have a forced character, and they can be worked out conclusively."#,
        r#"Mark Dvoretsky"#,
    ),
    (r#"As a rule, so-called \"#, r#"positional\"#),
    (
        r#"sacrifices are considered more difficult, and therefore more praise-worthy than those which are based exclusively on an exact calculation of tactical possibilities."#,
        r#"Alexander Alekhine"#,
    ),
    (
        r#"As a rule, the more mistakes there are in a game, the more memorable it remains, because you have suffered and worried over each mistake at the board."#,
        r#"Victor Korchnoi"#,
    ),
    (
        r#"As long as my opponent has not yet castled, on each move I seek a pretext for an offensive. Even when I realize that the king is not in danger."#,
        r#"Mikhail Tal"#,
    ),
    (
        r#"As often as not, his strategy consists of stifling Black's activity and then winning in an endgame thanks to his superior pawn structure."#,
        r#"Neil McDonald (1998)"#,
    ),
    (r#"Attack! Always Attack!"#, r#"Adolf Anderssen"#),
    (
        r#"Attackers may sometimes regret bad moves, but it is much worse to forever regret an opportunity you allowed to pass you by."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Avoidance of mistakes is the beginning, as it is the end, of mastery in chess."#,
        r#"Eugene Znosko-Borovsky"#,
    ),
    (
        r#"Barcza is the most versatile player in the opening. He sometimes plays P-KKt3 on the first, sometimes on the second, sometimes on the third, and sometimes only on the fourth move."#,
        r#"reputedly stated by Harry Golombek"#,
    ),
    (
        r#"Before Geller we did not understand the King's Indian Defence."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"Begone! Ignorant and impudent knight, not even in chess can a King be taken."#,
        r#"King Louis VI (reputedly stated to one of his knights in 1110 after he was nearly captured by enemy forces)"#,
    ),
    (
        r#"Black's d5-square is too weak."#,
        r#"Ulf Andersson  (on the Dragon variation)"#,
    ),
    (r#"Blitz chess kills your ideas."#, r#"Bobby Fischer"#),
    (
        r#"Bobby Fischer started off each game with a great advantage: after the opening he had used less time than his opponent and thus had more time available later on. The major reason why he never had serious time pressure was that his rapid opening play simply left sufficient time for the middlegame."#,
        r#"Edmar Mednis"#,
    ),
    (
        r#"Books on the openings abound; nor are works on the end game wanting; but those on the middle game can be counted on the fingers of one hand."#,
        r#"Harry Golombek"#,
    ),
    (
        r#"Boris Vasilievich was the only top-class player of his generation who played gambits regularly and without fear ... Over a period of 30 years he did not lose a single game with the King's Gambit, and among those defeated were numerous strong players of all generations, from Averbakh, Bronstein and Fischer, to Seirawan."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Botvinnik tried to take the mystery out of Chess, always relating it to situations in ordinary life. He used to call chess a typical inexact problem similar to those which people are always having to solve in everyday life."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"But alas! Like many another consummation devoutly to be wished, the actual performance was a disappointing one. (on the long awaited Lasker-Capablanca match in 1921)"#,
        r#"Fred Reinfeld"#,
    ),
    (
        r#"But how difficult it can be to gain the desired full point against an opponent of inferior strength, when this is demanded by the tournament position!"#,
        r#"Anatoly Karpov"#,
    ),
    (
        r#"But whatever you might say and whatever I might say, a machine which can play chess with people is one of the most marvellous wonders of our 20th century!"#,
        r#"David Bronstein"#,
    ),
    (
        r#"But you see when I play a game of Bobby, there is no style. Bobby played perfectly. And perfection has no style."#,
        r#"Miguel Najdorf"#,
    ),
    (
        r#"By all means examine the games of the great chess players, but don't swallow them whole. Their games are valuable not for their separate moves, but for their vision of chess, their way of thinking."#,
        r#"Anatoly Karpov"#,
    ),
    (
        r#"By positional play a master tries to prove and exploit true values, whereas by combinations he seeks to refute false values ... A combination produces an unexpected re-assessment of values."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"By some ardent enthusiasts Chess has been elevated into a science or an art. It is neither; but its principal characteristic seems to be what human nature mostly delights in a fight."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"By strictly observing Botvinnik's rule regarding the thorough analysis of one's own games, with the years I have come to realize that this provides the foundation for the continuous development of chess mastery."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"By the mid-1990s the number of people with some experience of using computers was many orders of magnitude greater than in the 1960s. In the Kasparov defeat they recognized that here was a great triumph for programmers, but not one that may compete with the human intelligence that helps us to lead our lives."#,
        r#"Igor Aleksander"#,
    ),
    (
        r#"By the time a player becomes a Grandmaster, almost all of his training time is dedicated to work on this first phase. The opening is the only phase that holds out the potential for true creativity and doing something entirely new."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"By what right does White, in an absolutely even position, such as after move one, when both sides have advanced 1. e4, sacrifice a pawn, whose recapture is quite uncertain, and open up his kingside to attack? And then follow up this policy by leaving the check of the black queen open? None whatever !"#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"Can you imagine the relief it gives a mother when her child amuses herself quietly for hours on end?"#,
        r#"Klara Polgar"#,
    ),
    (
        r#"Capablanca did not apply himself to opening theory (in which he never therefore achieved much), but delved deeply into the study of end-games and other simple positions which respond to technique rather than to imagination."#,
        r#"Max Euwe"#,
    ),
    (
        r#"Chess can help a child develop logical thinking, decision making, reasoning, and pattern recognition skills, which in turn can help math and verbal skills."#,
        r#"Susan Polgar"#,
    ),
    (
        r#"Chess can learn a lot from poker. First, chess media and sponsors should emphasize its glamorous aspects: worldwide traveling, parties and escape from real world responsibilities."#,
        r#"Jennifer Shahade"#,
    ),
    (
        r#"Chess can never reach its height by following in the path of science ... Let us, therefore, make a new effort and with the help of our imagination turn the struggle of technique into a battle of ideas."#,
        r#"Jose Capablanca"#,
    ),
    (
        r#"Chess continues to advance over time, so the players of the future will inevitably surpass me in the quality of their play, assuming the rules and regulations allow them to play serious chess. But it will likely be a long time before anyone spends 20 consecutive years as number one, as I did."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Chess is a bond of brotherhood amongst all lovers of the noble game, as perfect as free masonry. It is a leveller of rank - title, wealth, nationality, politics, religion - all are forgotten across the board."#,
        r#"Frederick Milne Edge"#,
    ),
    (
        r#"Chess is a contest between two men which lends itself particularly to the conflicts surrounding aggression."#,
        r#"Rueben Fine"#,
    ),
    (
        r#"Chess is a contributor to net human unhappiness, since the pleasure of victory is greatly exceeded by the pain of defeat."#,
        r#"Bill Hartston"#,
    ),
    (
        r#"Chess is a cure for headaches."#,
        r#"John Maynard Keynes"#,
    ),
    (
        r#"Chess is a game sufficiently rich in meaning that it is easily capable of containing elements of both tragedy and comedy."#,
        r#"Luke McShane"#,
    ),
    (
        r#"Chess is a game which reflects most honor on human wit."#,
        r#"Voltaire"#,
    ),
    (
        r#"Chess is a great game. No matter how good one is, there is always somebody better. No matter how bad one is, there is always somebody worse."#,
        r#"I.A. Horowitz"#,
    ),
    (
        r#"Chess is a matter of delicate judgement, knowing when to punch and how to duck."#,
        r#"Bobby Fischer"#,
    ),
    (r#"Chess is a matter of vanity."#, r#"Alexander Alekhine"#),
    (r#"Chess is a meritocracy."#, r#"Lawrence Day"#),
    (
        r#"Chess is a miniature version of life. To be successful, you need to be disciplined, assess resources, consider responsible choices and adjust when circumstances change."#,
        r#"Susan Polgar"#,
    ),
    (r#"Chess is a natural cerebral high."#, r#"Walter Browne"#),
    (
        r#"Chess is a sea in which a gnat may drink and an elephant may bathe."#,
        r#"Hindu proverb"#,
    ),
    (r#"Chess is a sport. A violent sport."#, r#"Marcel Duchamp"#),
    (r#"Chess is a test of wills."#, r#"Paul Keres"#),
    (
        r#"Chess is a unique cognitive nexus, a place where art and science come together in the human mind and are refined and improved by experience."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Chess is beautiful enough to waste your life for."#,
        r#"Hans Ree"#,
    ),
    (
        r#"Chess is eminently and emphatically the philosopher's game."#,
        r#"Paul Morphy"#,
    ),
    (
        r#"Chess is far too complex to be definitively solved with any technology we can conceive of today. However, our looked-down-upon cousin, checkers, or draughts, suffered this fate quite recently thanks to the work of Jonathan Schaeffer at the University of Alberta and his unbeatable program Chinook."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Chess is infinite, and one has to make only one ill-considered move, and one's opponent's wildest dreams will become reality."#,
        r#"David Bronstein"#,
    ),
    (
        r#"Chess is like a language, the top players are very fluent at it. Talent can be developed scientifically but you have to find first what you are good at."#,
        r#"Viswanathan Anand"#,
    ),
    (
        r#"Chess is like body-building. If you train every day, you stay in top shape. It is the same with your brain – chess is a matter of daily training."#,
        r#"Vladimir Kramnik"#,
    ),
    (r#"Chess is my life."#, r#"Victor Korchnoi"#),
    (
        r#"Chess is my profession. I am my own boss; I am free. I like literature and music, classical especially. I am in fact quite normal; I have a Bohemian profession without being myself a Bohemian. I am neither a conformist nor a great revolutionary."#,
        r#"Bent Larsen"#,
    ),
    (
        r#"Chess is not for the faint-hearted; it absorbs a person entirely. To get to the bottom of this game, he has to give himself up into slavery. Chess is difficult, it demands work, serious reflection and zealous research."#,
        r#"Wilhelm Steinitz"#,
    ),
    (r#"Chess is not for the timid."#, r#"Irving Chernev"#),
    (
        r#"Chess is not relaxing ; it's stressful even if you win."#,
        r#"Jennifer Shahade"#,
    ),
    (r#"Chess is one long regret."#, r#"Stephen Leacock"#),
    (
        r#"Chess is only a recreation and not an occupation."#,
        r#"Vladimir Lenin"#,
    ),
    (
        r#"Chess is something more than a game. It is an intellectual diversion which has certain artistic qualities and many scientific elements."#,
        r#"Jose Capablanca"#,
    ),
    (
        r#"Chess is the touchstone of intellect."#,
        r#"Johann Wolfgang von Goethe"#,
    ),
    (
        r#"Chess is thirty to forty percent psychology. You don't have this when you play a computer. I can't confuse it."#,
        r#"Judit Polgar"#,
    ),
    (
        r#"Chess is thriving. There are ever less round robin tournaments and ever more World Champions."#,
        r#"Robert Hübner (1990, Schach)"#,
    ),
    (r#"Chess is, above all, a fight."#, r#"Emanuel Lasker"#),
    (
        r#"Chess is, in essence, a game for children. Computers have exacerbated the trends towards youth because they now have an immensely powerful tool at their disposal and can absorb vast amounts of information extremely quickly."#,
        r#"Nigel Short"#,
    ),
    (
        r#"Chess masters as well as chess computers deserve less reverence than the public accords them."#,
        r#"Eliot Hearst"#,
    ),
    (
        r#"Chess programs are our enemies, they destroy the romance of chess. They take away the beauty of the game. Everything can be calculated."#,
        r#"Levon Aronian"#,
    ),
    (
        r#"Chess strategy as such today is still in its diapers, despite Tarrasch's statement 'We live today in a beautiful time of progress in all fields'. Not even the slightest attempt has been made to explore and formulate the laws of chess strategy."#,
        r#"Aron Nimzowitsch (1925)"#,
    ),
    (
        r#"Chess strength in general and chess strength in a specific match are by no means one and the same thing."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Chess will always be in the doldrums as a spectator sport while a draw is given equal mathematical value as a decisive result."#,
        r#"Michael Basman"#,
    ),
    (
        r#"Chess, like love, is infectious at any age."#,
        r#"Salo Flohr"#,
    ),
    (
        r#"Chess-play is a good and witty exercise of the mind for some kind of men, but if it proceed from overmuch study, in such a case it may do more harm than good; it is a game too troublesome for some men's brains."#,
        r#"Robt. Burton (1621) (clergyman and Librarian at Oxford University)"#,
    ),
    (
        r#"Combinations with a queen sacrifice are among the most striking and memorable ..."#,
        r#"Anatoly Karpov"#,
    ),
    (
        r#"Concentrate on material gains. Whatever your opponent gives you take, unless you see a good reason not to."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Condemned by theory, the Allgaier, certainly one of the most romantic of gambits, is generally successful in practice (and yet so rarely played). Why does the defender often seem hypnotized, quite demoralized?"#,
        r#"Tony Santasiere"#,
    ),
    (
        r#"Confidence is very important – even pretending to be confident. If you make a mistake but do not let your opponent see what you are thinking then he may overlook the mistake."#,
        r#"Viswanathan Anand"#,
    ),
    (
        r#"Contrary to many young colleagues I do believe that it makes sense to study the classics."#,
        r#"Magnus Carlsen"#,
    ),
    (
        r#"Deschapelles became a first-rate player in three days, at the age of something like thirty. Nobody ever believed the statement, not even Deschapelles himself, although his biographer declares he had told the lie so often that he at last forgot the facts of the case."#,
        r#"Frederick Milne Edge"#,
    ),
    (
        r#"Despite the development of chess theory, there is much that remains secret and unexplored in chess."#,
        r#"Vasily Smyslov"#,
    ),
    (
        r#"Do not bring your Queen out too early."#,
        r#"from Francisco Bernardina Calogno's poem 'On the Game of Chess' circa 1500"#,
    ),
    (
        r#"Do not permit yourself to fall in love with the end-game play to the exclusion of entire games. It is well to have the whole story of how it happened; the complete play, not the denouement only. Do not embrace the rag-time and vaudeville of chess."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"Do not pick a move from a list of computer lines - use your own brains. This is important, especially for young players. It's better to study a worse line well than to reproduce a better computer line."#,
        r#"Laszlo Hazai"#,
    ),
    (
        r#"Don't be afraid of losing, be afraid of playing a game and not learning something."#,
        r#"Dan Heisman"#,
    ),
    (
        r#"Don't worry about your rating, work on your playing strength and your rating will follow."#,
        r#"Dan Heisman"#,
    ),
    (
        r#"Don't worry kids, you'll find work. After all, my machine will need strong chess player-programmers. You will be the first."#,
        r#"Mikhail Botvinnik (to Karpov & students, 1965)"#,
    ),
    (
        r#"Drawn games are sometimes more scintillating than any conclusive contest."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"During a chess tournament a master must envisage himself as a cross between an ascetic monk and a beast of prey."#,
        r#"Alexander Alekhine"#,
    ),
    (
        r#"During the late Victorian period the majority of chess magazines printed increasing numbers of humorous stories, poems and anecdotes about the agonies and idiocies of women chess players, presumably as an antidote to the alarmed reaction of men to the fact that women were encroaching on their 'territory'."#,
        r#"British Chess Magazine"#,
    ),
    (
        r#"Emotional instability can be one of the factors giving rise to a failure by chess players in important duels. Under the influence of surging emotions (and not necessarily negative ones) we sometimes lose concentration and stop objectively evaluating the events that are taking place on the board."#,
        r#"Mark Dvoretsky"#,
    ),
    (
        r#"Endings of one rook and pawns are about the most common sort of endings arising on the chess board. Yet though they do occur so often, few have mastered them thoroughly. They are often of a very difficult nature, and sometimes while apparently very simple they are in reality extremely intricate."#,
        r#"Jose Capablanca"#,
    ),
    (
        r#"Enormous self-belief, intuition, the ability to take a risk at a critical moment and go in for a very dangerous play with counter-chances for the opponent - it is precisely these qualities that distinguish great players."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Errors have nothing to do with luck; they are caused by time pressure, discomfort or unfamiliarity with a position, distractions, feelings of intimidation, nervous tension, over-ambition, excessive caution, and dozens of other psychological factors."#,
        r#"Pal Benko"#,
    ),
    (
        r#"Even in the King's Gambit ... White is no longer trying to attack at all costs. He has had to adapt his approach and look for moves with a solid positional foundation"#,
        r#"Neil McDonald  (1998) "#,
    ),
    (
        r#"Even in the heat of a middlegame battle the master still has to bear in mind the outlines of a possible future ending."#,
        r#"David Bronstein"#,
    ),
    (
        r#"Even the best grandmasters in the world have had to work hard to acquire the technique of rook endings."#,
        r#"Paul Keres"#,
    ),
    (
        r#"Even the most distinguished players have in their careers experienced severe disappointments due to ignorance of the best lines or suspension of their own common sense."#,
        r#"Tigran Petrosian"#,
    ),
    (
        r#"Even when the time control has been reached, there is one situation where you want to act as if it has not: when your position is absolutely lost."#,
        r#"Edmar Mednis"#,
    ),
    (
        r#"Every Chess master was once a beginner."#,
        r#"Irving Chernev"#,
    ),
    (
        r#"Every great master will find it useful to have his own theory on the openings, which only he himself knows, a theory which is closely linked with plans for the middle game."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"Every month I look through some ten thousand games, so not as to miss any new ideas and trends."#,
        r#"Vladimir Kramnik"#,
    ),
    (r#"Every move creates a weakness."#, r#"Siegbert Tarrasch"#),
    (
        r#"Excellent ! I will still be in time for the ballet !"#,
        r#"Jose Capablanca (upon defeating Ossip Bernstein in the famous 29 move exhibition game played in Moscow in 1914, before setting off to the Bolshoi Theatre in horse-drawn carriage)"#,
    ),
    (
        r#"Excelling at chess has long been considered a symbol of more general intelligence. That is an incorrect assumption in my view, as pleasant as it might be."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Experience and the constant analysis of the most varied positions builds up a store of knowledge in a player's mind enabling him often at a glance to assess this or that position."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"Failing to open the center at the right moment - a common error by White in the Exchange Lopez - can allow Black an excellent game."#,
        r#"Andy Soltis"#,
    ),
    (
        r#"Far from all of the obvious moves that go without saying are correct."#,
        r#"David Bronstein"#,
    ),
    (
        r#"Few things are as psychologically brutal as chess."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"First and foremost it is essential to understand the essence, the overall idea of any fashionable variation, and only then include it in one's repertoire. Otherwise the tactical trees will conceal from the player the strategic picture of the wood, in which his orientation will most likely be lost."#,
        r#"Lev Polugaevsky"#,
    ),
    (
        r#"First restrain, next blockade, lastly destroy."#,
        r#"Aron Nimzowitsch"#,
    ),
    (
        r#"First-class players lose to second-class players because second-class players sometimes play a first-class game."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"Fischer is Fischer, but a knight is a knight!"#,
        r#"Mikhail Tal"#,
    ),
    (
        r#"For a game it is too serious, for seriousness too much of a game."#,
        r#"Moses Mendelssohn 1729-86"#,
    ),
    (
        r#"For every door the computers have closed they have opened a new one."#,
        r#"Viswanathan Anand"#,
    ),
    (
        r#"For me right now I think being the world number one is a bigger deal than being the world champion because I think it shows better who plays the best chess. That sounds self-serving but I think it’s also right. (2012)"#,
        r#"Magnus Carlsen"#,
    ),
    (
        r#"For me, chess is a language, and if it's not my native tongue, it is one I learned via the immersion method at a young age."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"For me, chess is at the same time a game, a sport, a science and an art. And perhaps even more than that,. There is something hard to explain to those who do not know the game well. One must first learn to play it correctly in order to savor its richness."#,
        r#"Bent Larsen"#,
    ),
    (
        r#"For me, chess is not a profession, it is a way of life, a passion. People may feel that I have conquered the peak and will not have to struggle. Financially, perhaps that is true; but as far as chess goes, I’m still learning a lot!"#,
        r#"Viswanathan Anand"#,
    ),
    (
        r#"For my victory over Capablanca I am indebted primarily to my superiority in the field of psychology. Capablanca played, relying almost exclusively on his rich intuitive talent. But for the chess struggle nowadays one needs a subtle knowledge of human nature, an understanding of the opponent's psychology."#,
        r#"Alexander Alekhine"#,
    ),
    (
        r#"For pleasure you can read the games collections of Andersson and Chigorin, but for benefit you should study Tarrasch, Keres and Bronstein."#,
        r#"Mikhail Tal"#,
    ),
    (
        r#"Fortunately I’ve got a weak character, so I never did decide to dedicate myself to only one of my professions. And I’m very glad. After all, if I’d rejected chess or music then my life wouldn’t have been two times, but a hundred times less interesting."#,
        r#"Mark Taimanov"#,
    ),
    (
        r#"From time to time, like many other players, I glance through my own games of earlier years, and return to positions and variations which have gone out of practice. I attempt to restore them, to find new ideas and plans."#,
        r#"Yefim Geller"#,
    ),
    (
        r#"Furman astounded me with his chess depth, a depth which he revealed easily and naturally, as if all he were doing was establishing well-known truths."#,
        r#"Anatoly Karpov"#,
    ),
    (
        r#"GM Naiditsch reckoned that me playing the King's Indian against Anand was something akin to a samurai running at a machine gun with a sword."#,
        r#"Hikaru Nakamura"#,
    ),
    (
        r#"Genius. It's a word. What does it really mean? If I win I'm a genius. If I don't, I'm not."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Go through detailed variations in your own time, think in a general way about the position in the opponent's time and you will soon find that you get into time trouble less often, that your games have more content to them, and that their general standard rises."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"Had I not played the Sicilian with Black I could have saved myself the trouble of studying for more than 20 years all the more popular lines of this opening, which comprise probably more than 25 percent of all published opening theory!"#,
        r#"Bent Larsen"#,
    ),
    (
        r#"Has he some psychological antipathy to realism? I am no psychologist, and cannot say. The fact remains that Euwe commits the most inexplicable mistakes in thoroughly favorable positions, and that this weakness has consistently tarnished his record."#,
        r#"Hans Kmoch"#,
    ),
    (
        r#"Haste is never more dangerous than when you feel that victory is in your grasp."#,
        r#"Eugene Znosko-Borovsky"#,
    ),
    (r#"Haste, the great enemy."#, r#"Eugene Znosko-Borowsky"#),
    (
        r#"Having spent alarmingly large chunks of my life studying the white side of the Open Sicilian, I find myself asking, why did I bother?"#,
        r#"Daniel King"#,
    ),
    (
        r#"He played with enormous energy and great fighting spirit. Offering him a draw was a waste of time. He would decline it politely, but firmly. \"#,
        r#"No, thank you,\"#,
    ),
    (
        r#"he would say and the fight would go on and on and on."#,
        r#"Lubomir Kavalek on Bent Larsen"#,
    ),
    (
        r#"He who has a slight disadvantage plays more attentively, inventively and more boldly than his antagonist who either takes it easy or aspires after too much. Thus a slight disadvantage is very frequently seen to convert into a good, solid advantage."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"Here is a definition which correctly reflects the course of thought and action of a grandmaster: The plan in a game of chess is the sum total of successive strategical operations which are each carried out according to separate ideas arising from the demands of the position."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"How come the little things bother you when you are in a bad position? They don't bother you in good positions."#,
        r#"Yasser Seirawan"#,
    ),
    (
        r#"However hopeless the situation appears to be there yet always exists the possibility of putting up a stubborn resistance."#,
        r#"Paul Keres"#,
    ),
    (
        r#"I ... have two vocations: chess and engineering. If I played chess only, I believe that my success would not have been significantly greater. I can play chess well only when I have fully convalesced from chess and when the 'hunger for chess' once more awakens within me."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"I always urge players to study composed problems and endgames."#,
        r#"Pal Benko"#,
    ),
    (
        r#"I am acutely conscious, from vast experience in opens, that guys around, say 2100 or more can definitely play chess and that one often has to work very hard to beat them."#,
        r#"Nigel Short"#,
    ),
    (
        r#"I am both sad and pleased that in his last tournament, Rashid Gibiatovich came to my home in Latvia. He did not take first place, but the prize for beauty, as always, he took with him. Players die, tournaments are forgotten, but the works of great artists are left behind them to live on forever. (on Nezhmetdinov)"#,
        r#"Mikhail Tal"#,
    ),
    (
        r#"I am pleased that in a match for the World Championship I was able to conduct a game in the style of Akiba Rubinstein, where the entire strategic course was maintained from the first to the last move. (on Game 7 of his 2012 match with Anand)"#,
        r#"Boris Gelfand"#,
    ),
    (
        r#"I am trying to beat the guy sitting across from me and trying to choose the moves that are most unpleasant for him and his style."#,
        r#"Magnus Carlsen"#,
    ),
    (
        r#"I believe in magic ... There is magic in the creative faculty such as great poets and philosophers conspicuously possess, and equally in the creative chessmaster."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"I believe most definitely that one must not only grapple with the problems on the board, one must also make every effort to combat the thoughts and will of the opponent."#,
        r#"Mikhail Tal"#,
    ),
    (
        r#"I believe that the best style is a universal one, tactical and positional at the same time ..."#,
        r#"Susan Polgar"#,
    ),
    (
        r#"I cannot claim to thoroughly enjoy coaching, because it is very hard work if you are even moderately conscientious. Nevertheless it does provide a degree of satisfaction, not to mention a steady income, which is why I do it occasionally."#,
        r#"Nigel Short"#,
    ),
    (
        r#"I cannot think that a player genuinely loving the game can get pleasure just from the number of points scored no matter how impressive the total. I will not speak of myself, but for the masters of the older generation, from whose games we learned, the aesthetic side was the most important."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"I can’t count the times I have lagged seemingly hopelessly far behind, and nobody except myself thinks I can win. But I have pulled myself in from desperate [situations]. When you are behind there are two strategies – counter-attack or all men to the defences. I’m good at finding the right balance between those."#,
        r#"Magnus Carlsen"#,
    ),
    (
        r#"I claim that nothing else is so effective in encouraging the growth of chess strength as such independent analysis, both of the games of the great players and your own."#,
        r#"Mikhail Botvinnik"#,
    ),
    (r#"Watch out for the tricky knights."#, r#"ChessNetwork"#),
    (
        r#"I think crazyhouse improves your standard chess."#,
        r#"ChessNetwork"#,
    ),
    (
        r#"The biggest tool for chess improvement would be playing against stronger opposition"#,
        r#"Peter Svidler"#,
    ),
    (
        r#"Chess is a battle between your aversion to thinking and your aversion to losing."#,
        r#"Anonymous"#,
    ),
    (
        r#"It was once said that Tal sacrificed 9 pawns for an attack"#,
        r#"Mato"#,
    ),
    (
        r#"Be well enough prepared that preparation won't play a role."#,
        r#"Magnus Carlsen"#,
    ),
    (r#"I don't study; I create."#, r#"Viktor Korchnoi"#),
    (
        r#"During the analysis, I discovered something very remarkable: the board is simply too small for two Queens of the same color. They only get in each other's way. I realize that this might sound stupid, but I fully mean it. The advantage is much less than one would expect by counting material."#,
        r#"Viktor Korchnoi"#,
    ),
    (
        r#"You'll be amazed at the people I've lost to while playing online."#,
        r#"Magnus Carlsen"#,
    ),
    (
        r#"[...], even extremely intoxicated my chess strength and knowledge is still in my bones."#,
        r#"Magnus Carlsen"#,
    ),
    (
        r#"I don't play unorthodox openings. I prefer to give mainstream openings my own spin."#,
        r#"Magnus Carlsen"#,
    ),
    (
        r#"Playing long games online just takes too much time. It's fun to play blitz once in a while, where you can rely more on your intuition, your instincts rather than pure calculation and analysis."#,
        r#"Magnus Carlsen"#,
    ),
    (
        r#"Fortune favors the lucky!"#,
        r#"Robert Houdart (Houdini author)"#,
    ),
    (
        r#"I don't berserk, I am not a caveman"#,
        r#"Magnus Carlsen"#,
    ),
    (
        r#"1.e4 is the move you play when you're young, naive, and believe the world owes you something. Open positions, infinite horizons - what's not to love? Well, I've got news for you, buddy: it's a cruel chess board out there."#,
        r#"John Bartholomew"#,
    ),
    (
        r#"Chess as a game is too serious; as a serious pursuit too frivolous."#,
        r#"Moses Mendelssohn"#,
    ),
    (r#"Chess makes me a better person"#, r#"Albert Badosa"#),
    (
        r#"All features for free; for everyone; forever."#,
        r#"lichess.org"#,
    ),
    (r#"We will never display ads."#, r#"lichess.org"#),
    (
        r#"We do not track you. It's a rare feature, nowadays."#,
        r#"lichess.org"#,
    ),
    (r#"Every chess player is a premium user."#, r#"lichess.org"#),
    (
        r#"I never lose. I either win or learn."#,
        r#"Nelson Mandela"#,
    ),
    (
        r#"For me art and chess are closely related, both are forms in which the self finds beauty and expression."#,
        r#"Vladimir Kramnik"#,
    ),
    (
        r#"No fantasy, however rich, no technique, however masterly, no penetration into the psychology of the opponent, however deep, can make a chess game a work of art, if these qualities do not lead to the main goal - the search for truth."#,
        r#"Vasily Smyslov"#,
    ),
    (
        r#"By strictly observing Botvinnik's rule regarding the thorough analysis of one's own games, with the years I have come to realize that this provides the foundation for the continuous development of chess mastery."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"On the chessboard, lies and hypocrisy do not survive long. The creative combination lays bare the presumption of a lie; the merciless fact, culminating in the checkmate, contradicts the hypocrite."#,
        r#"Emanuel Lasker"#,
    ),
];
