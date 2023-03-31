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

use textwrap::wrap;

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
pub fn print_quote(idx: Option<usize>) {
    let idx = if let Some(idx) = idx {
        idx
    } else {
        rand::thread_rng().gen_range(0..QUOTE_MAX)
    };

    let (quote, author) = QUOTE[idx];

    print!("{}: ", idx);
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
pub fn wrap_text(text: &str, width: usize) -> Vec<Cow<'_, str>> {
    wrap(text, width)
}

// The maximum number of quotes in the predefined list.
pub const QUOTE_MAX: usize = 963;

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
        r#"You are for me the queen on d8 and I am the pawn on d7!!"#,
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
        r#"I’m not a materialistic person, in that, I don’t suffer the lack or loss of money.  The absence of worldly goods I don’t look back on. For chess is a way I can be as materialistic as I want without having to sell my soul"#,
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
        r#"Neil McDonald  (1998)"#,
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
    (
        r#"'There is nothing new under the sun. It has all been done before.'"#,
        r#"Sherlock Holmes quoted in A Study in Scarlet"#,
    ),
    (
        r#"Everything has been thought of before"#,
        r#"the trick is to think of it again... – paraphrasing Goethe"#,
    ),
    (
        r#"Let no one say that I have said nothing new... the arrangement of the subject is new."#,
        r#"Blaise Pascal, Pensées (1670)"#,
    ),
    (
        r#"Words differently arranged have a different meaning and meanings differently arranged have a different effect."#,
        r#"Blaise Pascal"#,
    ),
    (
        r#"… though combinations are without number, the number of ideas are limited."#,
        r#"Eugene Znosko-Borowski"#,
    ),
    (
        r#"Daring ideas are like Chess men moved forward. They may be beaten, but they may start a winning game."#,
        r#"Johann Wolfgang von Goethe"#,
    ),
    (
        r#"Of Chess it has been said that life is not long enough for it, but that is the fault of life, not chess."#,
        r#"William Ewart Napier"#,
    ),
    (
        r#"For me, Chess is life and every game is like a new life. Every chess player gets to live many lives in one lifetime."#,
        r#"Eduard Gufeld"#,
    ),
    (
        r#"That's what chess is all about. One day you give your opponent a lesson, the next day he gives you one."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Chess is a forcing house where the fruits of character can ripen more fully than in life."#,
        r#"Edward Morgan Foster"#,
    ),
    (
        r#"Chess is a miniature version of life. To be successful, you need to be disciplined, assess resources, consider responsible choices and adjust when circumstances change."#,
        r#"Susan Polgar"#,
    ),
    (
        r#"The game of Chess is not merely an idle amusement; several very valuable qualities of the mind are to be acquired and strengthened by it, so as to become habits ready on all occasions, for life is a kind of chess."#,
        r#"Benjamin Franklin"#,
    ),
    (
        r#"Viewed in terms of psychoanalytic theory, the invention of chess expressed the triumph of secondary process thinking over the primary process. Actual warfare (is replaced by) a struggle which is organized, controlled, circumscribed and regulated."#,
        r#"Norman Reider"#,
    ),
    (
        r#"The slightest acquaintance with chess shows that it is a play-substitute for the art of war, and indeed it has been a favorite recreation of some of the greatest military leaders, from William the Conqueror to Napoleon. In the contest between the opposing armies the same tactics are displayed as in actual war, the same foresight and powers of calculation are necessary, the same capacity for divining the plans of the opponent, and the rigour with which decisions are followed by their consequences is, if anything, even more ruthless."#,
        r#"Ernest Jones"#,
    ),
    (
        r#"Chess may be but a game, a pastime, a relaxation; but Chess has at times absorbed the faculties of the intellectual in every clime; it numbers amongst its amateurs the greatest names of battle-fields and thrones; it tells of warriors, poets, painters, sculptors, statesmen and divines; it possesses a literature and language of its own; it makes enemies friends, and finds a temple on the ocean, in the fortress, and by the peaceful fireside."#,
        r#"Frederick Milne Edge"#,
    ),
    (
        r#"When a chess player looks at the board, he does not see a static mosaic, a 'still life', but a magnetic field of forces, charged with energy - as Faraday saw the stresses surrounding magnets and currents as curves in space; or as Van Gogh saw vortices in the skies of Provence."#,
        r#"Arthur Koestler"#,
    ),
    (
        r#"The Chess pieces are the block alphabet which shapes thoughts; and these thoughts, although making a visual design on the chessboard, express their beauty abstractly, like a poem."#,
        r#"Marcel Duchamp"#,
    ),
    (
        r#"The chess-board is the world, the pieces are the phenomena of the universe, the rules of the game are what we call the laws of Nature. The player on the other side is hidden from us. We know that his play is always fair, just, and patient. But we also know, to our cost, that he never overlooks a mistake, or makes the smallest allowance for ignorance."#,
        r#"Thomas Henry Huxley"#,
    ),
    (
        r#"Combinations have always been the most intriguing aspect of Chess. The masters look for them, the public applauds them, the critics praise them. It is because combinations are possible that chess is more than a lifeless mathematical exercise. They are the poetry of the game; they are to chess what melody is to music. They represent the triumph of mind over matter."#,
        r#"Rueben Fine"#,
    ),
    (
        r#"The pleasure to be derived from a chess combination lie in the feeling that a human mind is behind the game, dominating the inanimate pieces ... and giving them breath of life."#,
        r#"Richard Reti"#,
    ),
    (r#"Chess is a cold bath for the mind."#, r#"Sir John Simon"#),
    (
        r#"The Game of Chess is not merely an idle amusement; several very valuable qualities of the mind, useful in the course of human life, are to be acquired and strengthened by it, so as to become habits ready on all occasions; for life is a kind of Chess, in which we have points to gain, and competition or adversaries to contend with, and in which there is a vast variety of good and ill events, that are, in some degree, the effect of prudence, or want of it. By playing at Chess then, we may learn: First, Foresight; Second, Circumspection; Third, Caution; And lastly, We learn by Chess the habit of not being discouraged by present bad appearances in the state of our affairs; the habit of hoping for a favorable chance, and that of persevering in the secrets of resources."#,
        r#"Benjamin Franklin, 1779"#,
    ),
    (
        r#"When you are lonely, when you feel yourself an alien in the world, play Chess. This will raise your spirits and be your counselor in war."#,
        r#"Aristotle"#,
    ),
    (
        r#"No man is fit to command another that cannot command himself."#,
        r#"William Penn"#,
    ),
    (
        r#"Be an example to your men, in your duty and in private life. Never spare yourself, and let the troops see that you don't in your endurance of fatigue and privation. Always be tactful and well-mannered and teach your subordinates to do the same. Avoid excessive sharpness or harshness of voice, which usually indicates the man who has shortcomings of his own to hide."#,
        r#"Field Marshall Erwin Rommel"#,
    ),
    (
        r#"Mastering others is strength. Mastering yourself is true power."#,
        r#"Lao Tzu"#,
    ),
    (
        r#"Most of the chess masters of the first rank are men of culture, men of good social as well as intellectual training, as such qualities become more and more necessary every day."#,
        r#"Capablanca"#,
    ),
    (
        r#"Chess is so interesting in itself, as not to need the view of gain to induce engaging in it; and thence it is never played for money."#,
        r#"Benjamin Franklin, (Chess Made Easy, 1802)"#,
    ),
    (
        r#"The stock market and the gridiron and the battlefield aren't as tidy as the chessboard, but in all of them, a single, simple rule holds true: make good decisions and you'll succeed; make bad ones and you'll fail."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"[Chess] is the finest mental exercise. It develops concentration and logical reasoning; and it is one of the few games in which you cannot rectify a mistake. If you make a mistake, you lose, unless your opponent makes a worse mistake."#,
        r#"Capablanca (1919)"#,
    ),
    (
        r#"In all forms of strategy, it is necessary to maintain the combat stance in everyday life and to make your everyday stance your combat stance. You must research this well."#,
        r#"Miyamoto Musashi"#,
    ),
    (
        r#"A prince should therefore have no other aim or thought, nor take up any other thing for his study but war and it's organization and discipline, for that is the only art that is necessary to one who commands."#,
        r#"Niccolo Machiavelli, The Prince"#,
    ),
    (
        r#"Only a warrior chooses pacifism; others are condemned to it."#,
        r#"unknown"#,
    ),
    (
        r#"A cowardly act! What do I care about that? You may be sure that I should never fear to commit one if it were to my advantage."#,
        r#"Napoleon In war the heroes always outnumber the soldiers ten to one. – John Gray"#,
    ),
    (
        r#"Avoid the crowd. Do your own thinking independently. Be the Chess player, not the Chess piece"#,
        r#"Ralph Charell"#,
    ),
    (
        r#"In chess, at least, the brave inherit the earth."#,
        r#"Edmar Mednis, on the play of Tal"#,
    ),
    (r#"One mind, any weapon."#, r#"Hunter B. Armstrong"#),
    (
        r#"The pupil wants not so much to learn, as to learn how to learn."#,
        r#"Samuel Boden"#,
    ),
    (
        r#"The key to ultimate success is the determination to progress day by day."#,
        r#"Edmar Mednis"#,
    ),
    (
        r#"I’m not a materialistic person, in that, I don’t suffer the lack or loss of money. The absence of worldly goods I don’t look back on. For Chess is a way I can be as materialistic as I want without having to sell my soul."#,
        r#"Jamie Walter Adams"#,
    ),
    (
        r#"Great results, can be achieved with small forces."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"Today is victory over yourself of yesterday; tomorrow is your victory over lesser men."#,
        r#"Musashi"#,
    ),
    (
        r#"No chess grandmaster is normal; they only differ in the extent of their madness."#,
        r#"Viktor Korchnoi"#,
    ),
    (
        r#"Just as the pianist practices the most complicated pieces to improve the technique of his fingers, so too a grandmaster must keep his vision in trim by daily analysis of positions with sharp possibilities, and this applies whether he prefers such positions in his play or not."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"Play the move that forces the win in the simplest way. Leave the brilliancies to Alekhine, Keres and Tal."#,
        r#"Irving Chernev"#,
    ),
    (
        r#"Alekhine is a poet who creates a work of art out of something that would hardly inspire another man to send home a picture post card."#,
        r#"Max Euwe"#,
    ),
    (
        r#"It would be idle, and presumptuous, to wish to imitate the achievements of a Morphy or an Alekhine; but their methods and their manner of expressing themselves are within the reach of all."#,
        r#"Eugene Znosko-Borowski"#,
    ),
    (
        r#"Chess problems demand from the composer the same virtues that characterize all worthwhile art: originality, invention, conciseness, harmony, complexity, and splendid insincerity."#,
        r#"Vladimir Nabokov, Poems and Problems, 1969"#,
    ),
    (
        r#"Chess, like any creative activity, can exist only through the combined efforts of those who have creative talent, and those who have the ability to organize their creative work."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"I have always had a very vivid imagination, which I have, after a long struggle, partly succeeded in controlling in order to use it to better purpose, according to the requirements of the occasion."#,
        r#"Capablanca"#,
    ),
    (
        r#"No fantasy, however rich, no technique, however masterly, no penetration into the psychology of the opponent, however deep, can make a chess game a work of art, if these qualities do not lead to the main goal - the search for truth."#,
        r#"Vasily Smyslov"#,
    ),
    (
        r#"The process of making pieces in Chess do something useful (whatever it may be) has received a special name: it is called the attack. The attack is that process by means of which you remove obstructions."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"On the chessboard lies and hypocrisy do not survive long. The creative combination lays bare the presumption of a lie; the merciless fact, culminating in a checkmate, contradicts the hypocrite."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"Truth derives its strength not so much from itself as from the brilliant contrast it makes with what is only apparently true. This applies especially to Chess, where it is often found that the profoundest moves do not much startle the imagination."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"Everything in war is very simple, but the simplest thing is difficult."#,
        r#"Clausewitz"#,
    ),
    (
        r#"Botvinnik tried to take the mystery out of Chess, always relating it to situations in ordinary life. He used to call Chess a typical inexact problem similar to those which people are always having to solve in everyday life."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Chess is a very logical game and it is the man who can reason most logically and profoundly in it that ought to win."#,
        r#"Capablanca"#,
    ),
    (
        r#"The Chess pieces are the block alphabet which shapes thoughts; and these thoughts, although making a visual design on the chessboard, express their beauty abstractly, like a poem."#,
        r#"Marcel Duchamp"#,
    ),
    (
        r#"Via the squares on the chessboard, the Indians explain the movement of time and the age, the higher influences which control the world and the ties which link Chess with the human soul."#,
        r#"Al-Masudi"#,
    ),
    (
        r#"The battle for the ultimate truth will never be won. And that's why chess is so fascinating."#,
        r#"Hans Kmoch"#,
    ),
    (
        r#"Ultimately, you must forget about technique. The further you progress, the fewer teachings there are. The Great Path is really No Path."#,
        r#"Ueshiba Morihei"#,
    ),
    (
        r#"We are usually convinced more easily by reasons we have found ourselves than by those which have occurred to others."#,
        r#"Blaise Pascal, Pensées (1670)"#,
    ),
    (
        r#"All that matters on the chessboard is good moves."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"When everything on the board is clear it can be so difficult to conceal your thoughts from your opponent."#,
        r#"David Bronstein"#,
    ),
    (
        r#"Its just you and your opponent at the board and you’re trying to prove something."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Turning chess into poker and hoping for a "bluff" is not one of my convictions."#,
        r#"Tigran Petrosian"#,
    ),
    (
        r#"On the chessboard lies and hypocrisy do not last long."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"In chess, as it is played by masters, chance is practically eliminated."#,
        r#"Emanuel Lasker"#,
    ),
    (r#"The loser is always at fault."#, r#"Vasily Panov"#),
    (
        r#"The concept of 'talent' is formed under completely abstract criteria, having nothing in common with reality. But the reality is such that I don’t understand chess as a whole. But then again no one understands chess in its entirety. Perhaps talent is something else, in chess it is conditionality."#,
        r#"Alexander Morozevich"#,
    ),
    (
        r#"Our knowledge of circumstances has increased, but our uncertainty, instead of having diminished, has only increased. The reason of this is, that we do not gain all our experience at once, but by degrees; so our determinations continue to be assailed incessantly by fresh experience; and the mind, if we may use the expression, must always be under arms."#,
        r#"Clausewitz"#,
    ),
    (
        r#"The laws of circumstance are abolished by new circumstances."#,
        r#"Napoleon"#,
    ),
    (
        r#"Nothing is so healthy as a trashing at the proper time, and from few won games have I learned as much as I have from most of my defeats."#,
        r#"Capablanca"#,
    ),
    (
        r#"Do not mind losing, for it is only by learning that you will improve, and by losing, if you use the knowledge you gained, you will improve rapidly. If you play with a much better player, so much more likely that you will learn. Any ordinary man can learn a great deal of chess just as of music, art or science, if he cares to devote his time and attention to study of the game."#,
        r#"Capablanca"#,
    ),
    (
        r#"In order to make progress in chess, it is necessary to pay special attention to all the general principles, spending a little less time on the openings. Play the openings on the basis of your general knowledge of how to mobilize pieces and do not become involved in technicalities about whether the books recommend this or that move; to learn the openings by heart it is necessary to study a great number of books which, moreover, are sometimes wrong. However, if you study from the point of view of the general principles you are taking a more certain path for although a player’s intellect can fail at a given moment, principles well used never fail."#,
        r#"Capablanca"#,
    ),
    (
        r#"If the point of playing chess is as a battle of the intellect then most people would say that the memorization of other peoples ideas is something that is anathema to the spirit of chess."#,
        r#"Nigel Davies"#,
    ),
    (
        r#"Lead the ideas of your time and they will accompany and support you; fall behind them and they drag you along with them; oppose them and they will overwhelm you."#,
        r#"Napoleon"#,
    ),
    (
        r#"The Nation that makes a great distinction between its scholars and its warriors will have its thinking done by cowards and its fighting done by fools."#,
        r#"Thucydides"#,
    ),
    (
        r#"It is said the warrior's is the twofold Way of pen and sword, and he should have a taste for both Ways. Even if a man has no natural ability he can be a warrior by sticking assiduously to both divisions of the Way."#,
        r#"Miyamoto Musashi"#,
    ),
    (
        r#"You work for a long period of time and the results don't really show, but at some point everything just comes together and you start to play better, or get more confidence."#,
        r#"Fabiano Caruana"#,
    ),
    (
        r#"In all forms of strategy, it is necessary to maintain the combat stance in everyday life and to make your everyday stance your combat stance. You must research this well."#,
        r#"Miyamoto Musashi"#,
    ),
    (
        r#"The more you sweat in peace, the less you bleed in war."#,
        r#"George Hyman Rickover"#,
    ),
    (
        r#"It has been said that man is distinguished from animal in that he buys more books than he can read. I should like to suggest that the inclusion of a few chess books would help to make the distinction unmistakable."#,
        r#"Edward Lasker"#,
    ),
    (
        r#"Chess books should be used as we use glasses: to assist the sight, although some players make use of them as if they conferred sight."#,
        r#"Jose Capablanca"#,
    ),
    (
        r#"Fools say that they learn by experience. I prefer to profit by others' experience."#,
        r#"Otto von Bismark"#,
    ),
    (
        r#"It is hardly useful if you trustingly play through variation after variation from a book. It is a great deal more useful and more interesting if you take part actively in the analysis, find something yourself, and try to refute some of the author's conclusions."#,
        r#"Mark Dvoretsky"#,
    ),
    (
        r#"Ninety percent of the book variations have no great value, because either they contain mistakes or they are based on fallacious assumptions; just forget about the openings and spend all that time on the endings."#,
        r#"Jose Capablanca"#,
    ),
    (
        r#"The most intelligent inspection of any number of fine paintings will not make the observer a painter, nor will listening to a number of operas make the hearer a musician, but good judges of music and painting may so be formed. Chess differs from these. The intelligent perusal of fine games cannot fail to make the reader a better player and a better judge of the play of others."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"The young people have read my book. Now I have no chance."#,
        r#"Efim Bogolubow"#,
    ),
    (
        r#"Act like a man of thought. Think like a man of action."#,
        r#"Thomas Mann"#,
    ),
    (
        r#"Just as one man can beat ten, so a hundred men can beat a thousand, and a thousand men can beat ten thousand. In my strategy, one man is the same as ten thousand, so this strategy is the complete warrior's craft."#,
        r#"Miyamoto Musashi"#,
    ),
    (
        r#"There are two classes of men; those who are content to yield to circumstances and who play whist; those who aim to control circumstances, and who play chess."#,
        r#"Mortimer Collins"#,
    ),
    (
        r#"Whether in an advantageous position or a disadvantageous one, the opposite state should be always present to your mind."#,
        r#"Ts'ao Kung"#,
    ),
    (
        r#"Question to Rubinstein: "Who is your opponent tonight?" Answer: "Tonight I am playing against the black pieces.""#,
        r#"Akiba Rubinstein"#,
    ),
    (
        r#"Knowing the enemy enables you to take the offensive, knowing yourself enables you to stand on the defensive."#,
        r#"Sun Tzu"#,
    ),
    (r#"Every move creates a weakness."#, r#"Siegbert Tarrasch"#),
    (
        r#"Invincibility lies in the defense; the possibility of victory in the attack."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"Chess is eminently and emphatically the philosopher's game."#,
        r#"Paul Morphy"#,
    ),
    (
        r#"During a chess tournament a master must envisage himself as a cross between an ascetic monk and a beast of prey."#,
        r#"Alexander Alekhine"#,
    ),
    (
        r#"Chess is a miniature version of life. To be successful, you need to be disciplined, assess resources, consider responsible choices and adjust when circumstances change."#,
        r#"Susan Polgar"#,
    ),
    (
        r#"For success I consider three factors are necessary: firstly, an awareness of my own strengths and weaknesses; secondly, an accurate understanding of my opponent's strengths and weaknesses; thirdly, a higher aim than momentary satisfaction. I see this aim as being scientific and artistic achievements, which place the game of chess on a par with other arts."#,
        r#"Alexander Alekhine"#,
    ),
    (
        r#"Whoever sees no other aim in the game than that of giving checkmate to one's opponent will never become a good chess player."#,
        r#"Max Euwe"#,
    ),
    (
        r#"... The main thing that develops positional judgment, that perfects it and makes it many-sided, is detailed analytical work, sensible tournament practice, a self-critical attitude to your games and a rooting out of all the defects in your play."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"From triumph to downfall there is but one step. I have noted that, in the most momentous occasions, mere nothings have always decided the outcome of the greatest events."#,
        r#"Napoleon"#,
    ),
    (
        r#"To lose one's objective attitude to a position, nearly always means ruining your game."#,
        r#"David Bronstein"#,
    ),
    (
        r#"Chess teaches you to control the initial excitement you feel when you see something that looks good and it trains you to think objectively when in you're trouble."#,
        r#"Stanley Kubrick"#,
    ),
    (
        r#"When you see a good move, look for a better one."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"I often play a move I know how to refute."#,
        r#"Bent Larsen"#,
    ),
    (
        r#"You need not play well - just help your opponent to play badly."#,
        r#"Genrikh Chepukaitis"#,
    ),
    (
        r#"When you have finished analyzing all the variations and gone along all the branches of the tree of analysis you must first of all write the move down on your score sheet, before you play it."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"You sit at the board and suddenly your heart leaps. Your hand trembles to pick up the piece and move it. But what Chess teaches you is that you must sit there calmly and think about whether it's really a good idea and whether there are other better ideas."#,
        r#"Stanley Kubrick"#,
    ),
    (
        r#"The hardest part of chess is winning a won game."#,
        r#"Frank Marshall"#,
    ),
    (
        r#"The sign of a great Master is his ability to win a won game quickly and painlessly."#,
        r#"Irving Chernev"#,
    ),
    (
        r#"Under no circumstances should you play fast if you have a winning position. Forget the clock, use all your time and make good moves."#,
        r#"Pal Benko"#,
    ),
    (
        r#"You're never beaten until you admit it."#,
        r#"General George S. Patton, Jr."#,
    ),
    (
        r#"However hopeless the situation appears to be there yet always exists the possibility of putting up a stubborn resistance."#,
        r#"Paul Keres"#,
    ),
    (
        r#"Don't be afraid of losing, be afraid of playing a game and not learning something."#,
        r#"Dan Heisman"#,
    ),
    (
        r#"Nothing is so healthy as a trashing at the proper time, and from few won games have I learned as much as I have from most of my defeats."#,
        r#"Capablanca"#,
    ),
    (
        r#"I prefer to lose a really good game than to win a bad one."#,
        r#"David Levy"#,
    ),
    (
        r#"You may learn much more from a game you lose than from a game you win. You will have to lose hundreds of games before becoming a good player."#,
        r#"Jose Capablanca"#,
    ),
    (
        r#"Most players ... do not like losing, and consider defeat as something shameful. This is a wrong attitude. Those who wish to perfect themselves must regard their losses as lessons and learn from them what sorts of things to avoid in the future."#,
        r#"Jose Capablanca"#,
    ),
    (
        r#"Setbacks and losses are both inevitable and essential if you're going to improve and become a good, even great, competitor. The art is in avoiding catastrophic losses in the key battles."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Losing can persuade you to change what doesn't need to be changed, and winning can convince you everything is fine even if you are on the brink of disaster."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Loss generally occurs when a player overrates his advantage or for other reasons seeks to derive from a minute advantage a great return such as a forced win."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"All action takes place, so to speak, in a kind of twilight, which like a fog or moonlight, often tends to make things seem grotesque and larger than they really are."#,
        r#"Clausewitz"#,
    ),
    (
        r#"Rule #29: "Always make your opponent think you know more than you really know.""#,
        r#"General Phil Sheridan"#,
    ),
    (
        r#"You must take your opponent into a deep dark forest where 2+2=5, and the path leading out is only wide enough for one."#,
        r#"Mikhail Tal"#,
    ),
    (
        r#"You need not play well - just help your opponent to play badly."#,
        r#"Genrikh Chepukaitis"#,
    ),
    (
        r#"You must not let your opponent know how you feel."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"When your opponent can easily anticipate every move you make, your strategy deteriorates and becomes commoditized."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"You can't overestimate the importance of psychology in chess, and as much as some players try to downplay it, I believe that winning requires a constant and strong psychology not just at the board but in every aspect of your life."#,
        r#"Garry Kasparov"#,
    ),
    (r#"I start out by believing the worst."#, r#"Napoleon"#),
    (
        r#"Few things are as psychologically brutal as chess."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Psychology is the most important factor in chess."#,
        r#"Alexander Alekhine"#,
    ),
    (
        r#"Emotional instability can be one of the factors giving rise to a failure by chess players in important duels. Under the influence of surging emotions (and not necessarily negative ones) we sometimes lose concentration and stop objectively evaluating the events that are taking place on the board."#,
        r#"Mark Dvoretsky"#,
    ),
    (
        r#"...as man under pressure tends to give in to physical and intellectual weakness, only great strength of will can lead to the objective."#,
        r#"Clausewitz"#,
    ),
    (r#"In war, truth is the first casualty."#, r#"Aeschylus"#),
    (
        r#"Drawing general conclusions about your main weaknesses can provide a great stimulus to further growth."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"In chess, as in life, a man is his own most dangerous opponent."#,
        r#"Vasily Smyslov"#,
    ),
    (
        r#"My most difficult opponent is myself. When I am playing I often involuntarily make a world champion out of a candidate master."#,
        r#"Lev Polugaevsky"#,
    ),
    (
        r#"Mistrust is the most necessary characteristic of the chess player."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"Independence of thought is a (most) valuable quality in a chess-player, both at the board and when preparing for a game."#,
        r#"David Bronstein"#,
    ),
    (
        r#"Your practical results will improve when you play what you know, like and have confidence in."#,
        r#"Edmar Mednis"#,
    ),
    (
        r#"Winning is not a secret that belongs to a very few, winning is something that we can learn by studying ourselves, studying the environment and making ourselves ready for any challenge that is in front of us."#,
        r#"Garry Kasparov"#,
    ),
    (r#"The fear of war is worse than war itself."#, r#"Seneca"#),
    (
        r#"There are two classes of men; those who are content to yield to circumstances and who play whist; those who aim to control circumstances, and who play chess."#,
        r#"Mortimer Collins"#,
    ),
    (
        r#"...man is a frivolous, a specious creature, and like a chess-player cares more for the process of attaining his goal than for the goal itself."#,
        r#"Dostoyevsky"#,
    ),
    (
        r#"In life, as in Chess, one's own Pawns block one's way. A man's very wealth, ease, leisure, children, books, which should help him to win, more often checkmate him."#,
        r#"Charles Buxton"#,
    ),
    (
        r#"The technical phase can be boring because there is little opportunity for creavivity, for art. Boredom leads to complacency and mistakes."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Botvinnik tried to take the mystery out of Chess, always relating it to situations in ordinary life. He used to call Chess a typical inexact problem similar to those which people are always having to solve in everyday life."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Perception is strong and sight weak. In strategy it is important to see distant things as if they were close and to take a distanced view of close things."#,
        r#"Musashi"#,
    ),
    (
        r#"All great events hang by a single thread. The clever man takes advantage of everything, neglects nothing that may give him some added opportunity; the less clever man, by neglecting one thing, sometimes misses everything."#,
        r#"Napoleon"#,
    ),
    (
        r#"To know ten thousand things, know one well."#,
        r#"Miyamoto Musashi"#,
    ),
    (
        r#"As has happened so often in history, victory had bred a complacency and fostered an orthodoxy which led to defeat in the next war."#,
        r#"Sir Basil H. Liddell-Hart (Strategy, 1954; on the French military development between the World Wars)"#,
    ),
    (
        r#"I've seen - both in myself and my competitors - how satisfaction can lead to a lack of vigilance, then to mistakes and missed opportunities."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"It's the unconquerable soul of man, and not the nature of the weapon he uses, that ensures victory."#,
        r#"Napoleon"#,
    ),
    (
        r#"All right, they're on our left, they're on our right, they're in front of us, they're behind us...they can't get away this time."#,
        r#"Lt Gen Lewis B. Puller, USMC"#,
    ),
    (
        r#"A defeatist spirit must inevitably lead to disaster."#,
        r#"Eugene Znosko-Borovski"#,
    ),
    (
        r#"No one ever won a game by resigning."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"If a mistake or an inaccuracy occurs, there is no need to assume 'all is lost' and mope - one must reorient oneself quickly, and find a new plan to fit the new situation."#,
        r#"David Bronstein"#,
    ),
    (
        r#"How come the little things bother you when you are in a bad position? They don't bother you in good positions."#,
        r#"Yasser Seirawan"#,
    ),
    (
        r#"He who has a slight disadvantage plays more attentively, inventively and more boldly than his antagonist who either takes it easy or aspires after too much. Thus a slight disadvantage is very frequently seen to convert into a good, solid advantage."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"Later, ... I began to succeed in decisive games. Perhaps because I realised a very simple truth: not only was I worried, but also my opponent."#,
        r#"Mikhail Tal"#,
    ),
    (
        r#""Oh! this opponent, this collaborator against his will, whose notion of Beauty always differs from yours and whose means (strength, imagination, technique) are often too limited to help you effectively! What torment, to have your thinking and your fantasy tied down by another person!"#,
        r#"Alexander Alekhine"#,
    ),
    (
        r#"Nowadays grandmasters no longer study their opponent's games so much, but they study his character, his behavior and his temperament in the most thorough fashion."#,
        r#"David Bronstein"#,
    ),
    (
        r#"I am trying to beat the guy sitting across from me and trying to choose the moves that are most unpleasant for him and his style."#,
        r#"Magnus Carlsen"#,
    ),
    (
        r#"The effect to be sought is the dislocation of the opponent's mind and dispositions -- such an effect is the true gauge of an indirect approach."#,
        r#"Sir Basil H. Liddell-Hart (Strategy, 1954)"#,
    ),
    (
        r#"When strong, avoid them. If of high morale, depress them. Seem humble to fill them with conceit. If at ease, exhaust them. If united, separate them. Attack their weaknesses. Emerge to their surprise."#,
        r#"Sun Tzu"#,
    ),
    (r#"A player surprised is half beaten."#, r#"Chess Proverb"#),
    (
        r#"Ultimately, what separates a winner from a loser at the grandmaster level is the willingness to do the unthinkable. A brilliant strategy is, certainly, a matter of intelligence, but intelligence without audaciousness is not enough. Given the opportunity, I must have the guts to explode the game, to upend my opponent’s thinking and, in so doing, unnerve him. So it is in business: One does not succeed by sticking to convention."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Water shapes its course according to the nature of the ground over which it flows; the soldier works out his victory in relation to the foe whom he is facing."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"One must indeed be ignorant of the methods of genius to suppose that it allows itself to be cramped by forms. Forms are for mediocrity, and it is fortunate that mediocrity can act only according to routine. Ability takes its flight unhindered."#,
        r#"Napoleon"#,
    ),
    (
        r#"It is a mistake, too, to say that the face is the mirror of the soul. The truth is, men are very hard to know, and yet, not to be deceived, we must judge them by their present actions, but for the present only."#,
        r#"Napoleon"#,
    ),
    (
        r#"Some Warriors look fierce, but are mild. Some seem timid, but are vicious. Look beyond appearances; position yourself for the advantage."#,
        r#"Deng Ming-Dao"#,
    ),
    (
        r#"You can discover what your enemy fears most by observing the means he uses to frighten you."#,
        r#"an anonymous politician"#,
    ),
    (
        r#"Your body has to be in top condition. Your Chess deteriorates as your body does. You can't separate body from mind."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Above all else, before playing in competitions a player must have regard to his health, for if he is suffering from ill-health he cannot hope for success. In this connection the best of all tonics is 15 to 20 days in the fresh air, in the country."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"Since your mental state can have such dramatic effects on your body, obviously your physical condition can affect your mental well-being. It follows that regular physical conditioning should be part of your overall chess training."#,
        r#"Pal Benko"#,
    ),
    (
        r#"I spend around one hour per day on physical exercise. Exercise is a must for every chess player. As the proverb says, 'A sound mind in a sound body.'"#,
        r#"Humpy Koneru"#,
    ),
    (
        r#"Method rules his training, which blends the physical with the mental. How many chess masters put in, prior to an important match, an allotted time daily to bicycling and shadow-boxing, followed by a cold douche and a brisk rub down?"#,
        r#"Hans Kmoch, on Max Euwe"#,
    ),
    (
        r#"The stomach is an essential part of the Chess master."#,
        r#"Bent Larsen"#,
    ),
    (
        r#"The laws of chess do not permit a free choice: you have to move whether you like it or not."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"In short, the ideal way of playing a game would be rapid development of the pieces of strategic use for attack or defense, taking into account the fact that the two elements are Time and Position. Calm in defense and decisiveness in attack."#,
        r#"Capablanca"#,
    ),
    (
        r#"If you want to know how the Battle of the Bulge was won, ask my G4 (Logistics) Officer..."#,
        r#"Patton"#,
    ),
    (
        r#"He will win who knows how to handle both superior and inferior forces."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"However, if you study from the point of view of the general principles you are taking a more certain path for although a player’s intellect can fail at a given moment, principles well used never fail."#,
        r#"Capablanca"#,
    ),
    (
        r#"Strategy without tactics is the slowest route to victory. Tactics without strategy is the noise before defeat."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"The tactician must know what to do whenever something needs doing; the strategist must know what to do when nothing needs doing."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"Strategy requires thought, tactics require observation."#,
        r#"Max Euwe"#,
    ),
    (
        r#"We often hear the terms 'positional' and 'tactical' used as opposites. But this is as wrong as to consider a painting's composition unrelated to its subject. Just as there is no such thing as 'artistic' art, so there is no such thing as 'positional' chess."#,
        r#"Samuel Reshevsky"#,
    ),
    (
        r#"No matter how much theory progresses, how radically styles change, chess play is inconceivable without tactics."#,
        r#"Samuel Reshevsky"#,
    ),
    (
        r#"In general I consider that in chess everything rests on tactics. If one thinks of strategy as a block of marble, then tactics are the chisel with which a master operates, in creating works of chess art."#,
        r#"Tigran Petrosian"#,
    ),
    (
        r#"Tactics flow from a superior position."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Any material change in a position must come about by mate, a capture, or a Pawn promotion."#,
        r#"Purdy"#,
    ),
    (
        r#"Concentrate on material gains. Whatever your opponent gives you take, unless you see a good reason not to."#,
        r#"Bobby Fischer"#,
    ),
    (r#"Every move creates a weakness."#, r#"Siegbert Tarrasch"#),
    (
        r#"So in war, the way is to avoid what is strong, and strike at what is weak."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"Fortune, which has a great deal of power in other matters but especially in war, can bring about great changes in a situation through very slight forces."#,
        r#"Julius Caesar"#,
    ),
    (
        r#"The criterion of real strength is a deep penetration into the secrets of a position."#,
        r#"Tigran Petrosian"#,
    ),
    (
        r#"We are not fit to lead an army on the march unless we are familiar with the face of the country -- its mountains and forests, its pitfalls and precipices, its marshes and swamps."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"The laws of circumstance are abolished by new circumstances."#,
        r#"Napoleon"#,
    ),
    (
        r#"It is the aim of the modern school, not to treat every position according to one general law, but according to the principle inherent in the position."#,
        r#"Richard Reti"#,
    ),
    (
        r#"Bring all your pieces out! Give them scope! Occupy the central squares!"#,
        r#"Tarrasch"#,
    ),
    (
        r#"Chess is a terrible game. If you have no center, your opponent has a freer position. If you do have a center, then you really have something to worry about!"#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"Once we have chosen the right formation in the centre we have created opportunities for our pieces and laid the foundation of subsequent victory."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"If the defender is forced to give up the center, then every possible attack follows almost of itself."#,
        r#"Tarrasch"#,
    ),
    (
        r#"By reinforcing every part, (the opponent) weakens every part."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"Weak points or holes in the opponent’s position must be occupied by pieces not Pawns."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"Do you realize Fischer almost never has any bad pieces? He exchanges them, and the bad pieces remain with his opponents."#,
        r#"Yuri Balashov"#,
    ),
    (
        r#"The most important feature of the Chess position is the activity of the pieces. This is absolutely fundamental in all phases of the game: Opening, Middlegame and especially Endgame. The primary constraint on a piece’s activity is the Pawn structure."#,
        r#"Michael Stean"#,
    ),
    (
        r#"Pawns: they are the soul of this game, they alone form the attack and defense."#,
        r#"Philidor"#,
    ),
    (
        r#"Nothing so easily ruins a position as pawn moves."#,
        r#"Tarrasch"#,
    ),
    (
        r#"The older I grow, the more I value pawns."#,
        r#"Paul Keres"#,
    ),
    (
        r#"The task of the positional player is systematically to accumulate slight advantages and try to convert temporary advantages into permanent ones, otherwise the player with the better position runs the risk of losing it."#,
        r#"Wilhelm Steinitz"#,
    ),
    (
        r#"A passed Pawn increases in strength as the number of pieces on the board diminishes"#,
        r#"Capablanca"#,
    ),
    (
        r#"The winning of a Pawn among good players of even strength often means the winning of the game."#,
        r#"Capablanca"#,
    ),
    (
        r#"Simplify, simplify, simplify! I say, let your affairs be as two or three, and not a hundred or a thousand; instead of a million count half a dozen, and keep your accounts on your thumb-nail."#,
        r#"Henry David Thoreau"#,
    ),
    (
        r#"Though most people love to look at the games of the great attacking masters, some of the most successful players in history have been the quiet positional players. They slowly grind you down by taking away your space, tying up your pieces, and leaving you with virtually nothing to do !"#,
        r#"Yasser Seirawan"#,
    ),
    (
        r#"The highest art of the chessplayer lies in not allowing your opponent to show you what he can do."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"[The] aim is not so much to seek battle as to seek a strategic situation so advantageous that if it does not of itself produce the decision, its continuation by a battle is sure to achieve this. In other words, dislocation is the aim of strategy."#,
        r#"Sir Basil H. Liddell-Hart (Strategy)"#,
    ),
    (
        r#"The battlefield is a scene of constant chaos. The winner will be the one who controls that chaos, both his own and the enemy's."#,
        r#"Napoleon Bonaparte"#,
    ),
    (
        r#"I love all positions. Give me a difficult positional game, I will play it. Give me a bad position, I will defend it. Openings, endgames, complicated positions, dull draws, I love them and I will do my very best. But totally won positions, I cannot stand them."#,
        r#"Hein Donner"#,
    ),
    (
        r#"It is rightly said that the most difficult thing in chess is winning a won position."#,
        r#"Vladimir Kramnik"#,
    ),
    (
        r#"Thus it is that in war the victorious strategist only seeks battle after the victory is won, whereas he who is destined to defeat first fights and afterwards looks for victory."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"It is not a move, even the best move that you must seek, but a realizable plan."#,
        r#"Eugene Znosko-Borovsky"#,
    ),
    (
        r#"It is better to follow out a plan consistently even if it isn't the best one than to play without a plan at all. The worst thing is to wander about aimlessly."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"A bad plan is better than none at all."#,
        r#"Frank Marshall"#,
    ),
    (
        r#"To find the right plan is just as hard as looking for its sound justification."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"The enemy of a good plan is the dream of a perfect plan."#,
        r#"Clausewitz"#,
    ),
    (
        r#"A plan is made for a few moves only, not for the whole game."#,
        r#"Reuben Fine"#,
    ),
    (
        r#"Capture of the adverse King is the ultimate but not the first object of the game."#,
        r#"Wilhelm Steinitz"#,
    ),
    (
        r#"Whoever sees no other aim in the game than that of giving checkmate to one's opponent will never become a good chess player."#,
        r#"Max Euwe"#,
    ),
    (
        r#"When strong, avoid them. If of high morale, depress them. Seem humble to fill them with conceit. If at ease, exhaust them. If united, separate them. Attack their weaknesses. Emerge to their surprise."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"All obvious moves look dubious in analysis after the game."#,
        r#"Korchnoi"#,
    ),
    (
        r#"Perception is strong and sight weak. In strategy it is important to see distant things as if they were close and to take a distanced view of close things."#,
        r#"Musashi"#,
    ),
    (
        r#"The study of typical plans is something that the leading grandmasters devote a great deal of time to. I would say that the most far-seeing of them devote as much time to this as to the study of openings."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"Analysis is a glittering opportunity for training: it is just here that capacity for work, perseverance and stamina are cultivated, and these qualities are, in truth, as necessary to a chess player as a marathon runner."#,
        r#"Lev Polugaevsky"#,
    ),
    (
        r#"Knowing the enemy enables you to take the offensive, knowing yourself enables you to stand on the defensive."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"Ponder and deliberate before you make a move."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"If we wish to wrest an advantage from the enemy, we must not fix our minds on that alone, but allow for the possibility of the enemy also doing some harm to us, and let this enter as a factor into our calculations."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"A Chess game is a dialogue, a conversation between a player and his opponent. Each move by the opponent may contain threats or be a blunder, but a player cannot defend against threats or take advantage of blunders if he does not first ask himself: What is my opponent planning after each move?"#,
        r#"Bruce A. Moon"#,
    ),
    (
        r#"What is the Threat??"#,
        r#"Anon (a question to always ask of both your own and the opponent's moves...)"#,
    ),
    (
        r#"A Threat is more powerful than its execution."#,
        r#"Tartakover"#,
    ),
    (
        r#"The spot where we intend to fight must not be made known; for then the enemy will have to prepare against a possible attack at several different points."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"One charming characteristic of many flank attacks I could mention is that they do not very often lead to simplification: if the attack is parried, there usually are still opportunities left for initiating action in another sector."#,
        r#"Bent Larsen"#,
    ),
    (
        r#"To ensure attaining an objective, one should have alternate objectives. An attack that converges on one point should threaten, and be able to diverge against another. Only by this flexibility of aim can strategy be attuned to the uncertainty of war."#,
        r#"Sir Basil H. Liddell-Hart (Strategy, 1954)"#,
    ),
    (
        r#"So do many calculations lead to victory, and few calculations to defeat."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"I claim that nothing else is so effective in encouraging the growth of chess strength as such independent analysis, both of the games of the great players and your own."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"It is hardly useful if you trustingly play through variation after variation from a book. It is a great deal more useful and more interesting if you take part actively in the analysis, find something yourself, and try to refute some of the author's conclusions."#,
        r#"Mark Dvoretsky"#,
    ),
    (
        r#"White lost because he failed to remember the right continuation and had to think up the moves himself."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"The most difficult art is not in the choice of men, but in giving to the men chosen the highest service of which they are capable."#,
        r#"Napoleon"#,
    ),
    (
        r#"Dazzling combinations are for the many, shifting wood is for the few."#,
        r#"George Kieninger"#,
    ),
    (
        r#"Human affairs are like a chess game: only those who do not take it seriously can be called good players."#,
        r#"Hung Tzu Ch'eng"#,
    ),
    (
        r#"Everything in war is very simple, but the simplest thing is difficult."#,
        r#"Clausewitz"#,
    ),
    (r#"Speed is fine but accuracy is final."#, r#"Bill Jordan"#),
    (
        r#"Inclined to simplicity, I always play carefully and try to avoid unnecessary risks. I consider my method to be right as any superfluous “daring” runs counter to the essential character of chess, which is not a gamble but a purely intellectual combat conducted in accordance with the exact rules of logic."#,
        r#"Capablanca"#,
    ),
    (
        r#"A win by an unsound combination, however showy, fills me with artistic horror."#,
        r#"Wilhelm Steinitz"#,
    ),
    (
        r#"Never do an enemy a small injury."#,
        r#"Niccolo Machiavelli"#,
    ),
    (
        r#"A combination is a blend of ideas"#,
        r#"pins, forks, discovered checks, double attacks – which endow the pieces with magical powers. – I. Chernev"#,
    ),
    (
        r#"It is a profound mistake to imagine that the art of combination depends only on natural talent, and that it cannot be learned. Every player knows that all (or almost all) combinations arise from a recollection of familiar elements."#,
        r#"Richard Reti"#,
    ),
    (
        r#"According to such great attacking players as Bronstein and Tal, most combinations are inspired by the player's memories of earlier games."#,
        r#"Pal Benko"#,
    ),
    (
        r#"In almost any position the boundless possibilities of chess enable a new or at least a little-studied continuation to be found."#,
        r#"Tigran Petrosian"#,
    ),
    (
        r#"Combinations have always been the most intriguing aspect of Chess. The masters look for them, the public applauds them, the critics praise them. It is because combinations are possible that chess is more than a lifeless mathematical exercise. They are the poetry of the game; they are to chess what melody is to music. They represent the triumph of mind over matter."#,
        r#"Rueben Fine"#,
    ),
    (
        r#"The pleasure to be derived from a chess combination lie in the feeling that a human mind is behind the game, dominating the inanimate pieces ... and giving them breath of life."#,
        r#"Richard Reti"#,
    ),
    (
        r#"By positional play a master tries to prove and exploit true values, whereas by combinations he seeks to refute false values ... A combination produces an unexpected re-assessment of values."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"In battle, there are not more than two methods of attack—the direct and the indirect; yet these two in combination give rise to an endless series of maneuvers."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"This high proportion of history's decisive campaigns, the significance of which is enhanced by the comparative rarity of the direct approach, enforces the conclusion that the indirect is by far the most hopeful and economic form of strategy."#,
        r#"Sir Basil H. Liddell-Hart (Strategy, 1954)"#,
    ),
    (
        r#"It has been stated that a characteristic mark of a combination is surprise; surprise for the defender, not for the assailant, since otherwise the combination will probably be unsound."#,
        r#"Eugene Znosko-Borowski"#,
    ),
    (
        r#"The combination player thinks forward; he starts from the given position, and tries the forceful moves in his mind."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"Half the variations which are calculated in a tournament game turn out to be completely superfluous. Unfortunately, no one knows in advance which half."#,
        r#"Jan Timman"#,
    ),
    (
        r#"A thorough understanding of the typical mating continuations makes the most complicated sacrificial combinations leading up to them not only not difficult, but almost a matter of course."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"The most difficult art is not in the choice of men, but in giving to the men chosen the highest service of which they are capable."#,
        r#"Napoleon"#,
    ),
    (
        r#"Impossible is the word found only in a fool's dictionary. Wise people create opportunities for themselves and make everything possible..."#,
        r#"Napoleon"#,
    ),
    (
        r#"So in war, the way is to avoid what is strong, and strike at what is weak."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"If in a battle, I seize a bit of debatable land with a handful of soldiers, without having done anything to prevent an enemy bombardment of the position, would it ever occur to me to speak of a conquest of the terrain in question? Obviously not. Then why should I do so in chess?"#,
        r#"Aaron Nimzowitsch"#,
    ),
    (
        r#"Strategically important points should be overprotected. If the pieces are so engaged, they get their regard in the fact that they will then find themselves well posted in every respect."#,
        r#"Aaron Nimzowitsch"#,
    ),
    (
        r#"Pursue one great decisive aim with force and determination."#,
        r#"Clausewitz"#,
    ),
    (
        r#"The spot where we intend to fight must not be made known; for then the enemy will have to prepare against a possible attack at several different points."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"If he sends reinforcements everywhere, he will everywhere be weak."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"Concentration is the secret of strengths in politics, in war, in trade, in short in all management of human affairs."#,
        r#"Ralph Waldo Emerson"#,
    ),
    (
        r#"… in chess"#,
        r#"as in any conflict – success lies in the attack. – Max Euwe"#,
    ),
    (
        r#"The process of making pieces in Chess do something useful (whatever it may be) has received a special name: it is called the attack. The attack is that process by means of which you remove obstructions."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"Opportunities multiply as they are seized."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"The most powerful weapon in Chess is to have the next move."#,
        r#"David Bronstein"#,
    ),
    (
        r#"...only the player with the initiative has the right to attack."#,
        r#"William Steinitz"#,
    ),
    (
        r#"Examine moves that smite! A good eye for smites is far more important than a knowledge of strategical principles."#,
        r#"Purdy"#,
    ),
    (
        r#"You have to have the fighting spirit. You have to force moves and take chances."#,
        r#"Bobby Fischer"#,
    ),
    (
        r#"Thus the expert in battle moves the enemy, and is not moved by him."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"The first principle of attack - Don't let the enemy develop!"#,
        r#"Rueben Fine"#,
    ),
    (r#"Logistics is the Soul of War."#, r#"Napoleon"#),
    (
        r#"In maneuver warfare, we attempt not to destroy the entire enemy force but to render most of it irrelevant."#,
        r#"Lt. Col. Robert R. Leonhard, U.S.A."#,
    ),
    (
        r#"If your opponent cannot do anything active, then don't rush the position; instead you should let him sit there, suffer, and beg you for a draw."#,
        r#"Jeremy Silman"#,
    ),
    (
        r#"When you have an enemy in your power, deprive him of the means of ever injuring you."#,
        r#"Napoleon"#,
    ),
    (
        r#"The important thing in strategy is to suppress the enemy's useful actions but allow his useless actions."#,
        r#"Musashi"#,
    ),
    (
        r#"The spot where we intend to fight must not be made known; for then the enemy will have to prepare against a possible attack at several different points."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"The highest generalship is to compel the enemy to disperse his army, and then to concentrate superior force against each fraction in turn."#,
        r#"Col. Henderson"#,
    ),
    (
        r#"Surprise becomes effective when we suddenly face the enemy at one point with far more troops than he expected. This type of numerical superiority is quite distinct from numerical superiority in general: it is the most powerful medium in the art of war."#,
        r#"Clausewitz"#,
    ),
    (
        r#"So in war, the way is to avoid what is strong, and strike at what is weak."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"Without error there can be no brilliancy."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"[Chess] is the finest mental exercise. It develops concentration and logical reasoning; and it is one of the few games in which you cannot rectify a mistake. If you make a mistake, you lose, unless your opponent makes a worse mistake."#,
        r#"Capablanca"#,
    ),
    (
        r#"A game is always won through a mistake."#,
        r#"Tartakower"#,
    ),
    (
        r#"The blunders are all there on the board, waiting to be made."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"Gentlemen, when the enemy is committed to a mistake we must not interrupt him too soon."#,
        r#"Horatio Nelson"#,
    ),
    (
        r#"Hence that general is skilful in attack whose opponent does not know what to defend; and he is skillful in defense whose opponent does not know what to attack."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"Select the tactic of seeming to come from the East and attacking from the West; avoid the solid, attack the hollow; attack; withdraw; deliver a lightning blow, seek a lightning decision. When guerrillas engage a stronger enemy, they withdraw when he advances; harass him when he stops; strike him when he is weary; pursue him when he withdraws."#,
        r#"Mao Tse-Tung (On Guerrilla Warfare, 1937)"#,
    ),
    (
        r#"A quiet move in the midst of an attack is the master's trademark."#,
        r#"Anon"#,
    ),
    (
        r#"Not all artists may be chess players, but all chess players are artists."#,
        r#"Marcel Duchamp"#,
    ),
    (
        r#"… a 'quiet' move is the epitome of finesse. A soft answer turns away wrath, but its subdued quality makes it no less efficient."#,
        r#"Hans Kmoch"#,
    ),
    (
        r#"What would Chess be without silly mistakes?"#,
        r#"Kurt Richter"#,
    ),
    (
        r#"People who want to improve should take their defeats as lessons, and endeavor to learn what to avoid in the future. You must also have the courage of your convictions. If you think your move is good, make it."#,
        r#"Jose Capablanca"#,
    ),
    (
        r#"Confidence is very important"#,
        r#"even pretending to be confident. If you make a mistake but do not let your opponent see what you are thinking then he may overlook the mistake. – Viswanathan Anand"#,
    ),
    (
        r#"To avoid mistakes is the beginning, as it is the end, of mastery in chess."#,
        r#"Znosko-Borovsky"#,
    ),
    (
        r#"Chess is infinite, and one has to make only one ill-considered move, and one`s opponent`s wildest dreams will become reality."#,
        r#"David Bronstein"#,
    ),
    (
        r#"One bad move nullifies forty good ones."#,
        r#"I.A. Horowitz"#,
    ),
    (
        r#"A descriptive justification can be given for almost every mistake."#,
        r#"adapted from Nigel Davies"#,
    ),
    (
        r#"Errors have nothing to do with luck; they are caused by time pressure, discomfort or unfamiliarity with a position, distractions, feelings of intimidation, nervous tension, overambition, excessive caution, and dozens of other psychological factors."#,
        r#"Pal Benko"#,
    ),
    (
        r#"In the endgame, the most common errors, besides those resulting from ignorance of theory, are caused by either impatience, complacency, exhaustion, or all of the above."#,
        r#"Pal Benko"#,
    ),
    (
        r#"Some things are really hard to do, almost impossible to do, like playing perfectly in extremely complicated positions. But it really bugs me when I miss things that I really shouldn't have. I am always going to make mistakes. I don't have any illusions that my understanding of chess is perfect or anything like that. It's just that I have to work on relatively simple mistakes. When I can lower the percentage of such mistakes then things are going to be much better."#,
        r#"Magnus Carlsen"#,
    ),
    (
        r#"The first order of business for a General is to secure himself against defeat."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"Winning isn't everything... but losing is nothing."#,
        r#"Mednis, on the importance of fighting for a draw To secure ourselves against defeat lies in our own hands, but the opportunity of defeating the enemy is provided by the enemy himself. – Sun Tzu"#,
    ),
    (
        r#"When you don’t know what to play, wait for an idea to come into your opponent’s mind. You may be sure that idea will be wrong."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"When you defend, try not to worry or become upset. Keep your cool and trust your position - it's all you've got."#,
        r#"Pal Benko"#,
    ),
    (
        r#"Setbacks and losses are both inevitable and essential if you're going to improve and become a good, even great, competitor. The art is in avoiding catastrophic losses in the key battles."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"A defensive war is apt to betray us into too frequent detachment. Those generals who have had but little experience attempt to protect every point, while those who are better acquainted with their profession, having only the capital object in view, guard against a decisive blow, and acquiesce in small misfortunes to avoid greater."#,
        r#"Frederick the Great"#,
    ),
    (
        r#"To avoid losing a piece, many a person has lost the game."#,
        r#"Savielly Tartakover"#,
    ),
    (
        r#"It is dangerous to maintain equality at the cost of placing the pieces passively."#,
        r#"Anatoly Karpov"#,
    ),
    (
        r#"Every action is seen to fall into one of three main categories, guarding, hitting, or moving. Here, then, are the elements of combat, whether in war of pugilism."#,
        r#"B. H. Liddell-Hart"#,
    ),
    (r#"Do nothing which is of no use."#, r#"Musashi"#),
    (
        r#"...only the player with the initiative has the right to attack."#,
        r#"William Steinitz"#,
    ),
    (
        r#"It's less about physical training, in the end, than it is about the mental preparation: boxing is a chess game. You have to be skilled enough and have trained hard enough to know how many different ways you can counterattack in any situation, at any moment."#,
        r#"Jimmy Smits"#,
    ),
    (
        r#"The best form of defense is attack."#,
        r#"Karl von Clausewitz"#,
    ),
    (
        r#"… the old aphorism holds good, that after the attack has been repulsed, the counterattack is generally decisive."#,
        r#"Reti"#,
    ),
    (
        r#"In modern praxis lost positions are salvaged most often when the play is highly complicated with many sharp dynamic variations to be calculated."#,
        r#"Leonid Shamkovich"#,
    ),
    (
        r#"Playing for complications is an extreme measure that a player should adopt only when he cannot find a clear and logical plan."#,
        r#"Alexander Alekhine"#,
    ),
    (
        r#"A good sacrifice is one that is not necessarily sound but leaves your opponent dazed and confused."#,
        r#"Rudolph Spielmann"#,
    ),
    (
        r#"Although our intellect always longs for clarity and certainty, our nature often finds uncertainty fascinating."#,
        r#"Clausewitz"#,
    ),
    (
        r#"From the sublime to the ridiculous there is but one step."#,
        r#"Napoleon"#,
    ),
    (
        r#"There are cases in which the greatest daring is the greatest wisdom."#,
        r#"Clausewitz, (On War)"#,
    ),
    (r#"Haste, the great enemy."#, r#"Eugene Znosko-Borowski"#),
    (r#"Time trouble is blunder time."#, r#"Alexander Kotov"#),
    (
        r#"Whatever the Way, the master of strategy does not appear fast….Of course, slowness is bad. Really skillful people never get out of time, and are always deliberate, and never appear busy."#,
        r#"Musashi"#,
    ),
    (
        r#"By playing slowly during the early phases of a game I am able to grasp the basic requirements of each position. Then, despite being in time pressure, I have no difficulty in finding the best continuation. Incidentally, it is an odd fact that more often than not it is my opponent who gets the jitters when I am compelled to make these hurried moves."#,
        r#"Samuel Reshevsky"#,
    ),
    (
        r#"The worst enemy of the strategist is the clock. Time trouble ... Reduces us all to pure reflex and reaction, tactical play. Emotion and instinct cloud our strategic vision when there is no time for proper evaluation."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"The fact that a player is very short of time is to my mind, as little to be considered as an excuse as, for instance, the statement of the law-breaker that he was drunk at the time he committed the crime."#,
        r#"Alexander Alekhine"#,
    ),
    (
        r#"The most important lesson I learned ... was that the winner of a gunplay usually was the one who took his time."#,
        r#"Wyatt Earp"#,
    ),
    (
        r#"Go through detailed variations in your own time, think in a general way about the position in the opponent's time and you will soon find that you get into time trouble less often, that your games have more content to them, and that their general standard rises."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"When my opponent's clock is going I discuss general considerations in an internal dialogue with myself. When my own clock is going I analyse concrete variations."#,
        r#"Mikhail Botvinnik"#,
    ),
    (
        r#"You will already have noticed how often Capablanca repeated moves, often returning to positions which he had had before. This is not lack of deciciveness or slowness, but the employment of a basic endgame principle which is 'Do not hurry.'"#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"Haste is never more dangerous than when you feel that victory is in your grasp."#,
        r#"Eugene Znosko-Borovsky"#,
    ),
    (
        r#"The game might be divided into three parts, the opening, the middle-game and the end-game. There is one thing you must strive for, to be equally efficient in the three parts."#,
        r#"Jose Capablanca"#,
    ),
    (
        r#"Chess players should acquire knowledge of the three phases [opening, middlegame, endgame] of the game equably, and not pay excessive study to any one. In the opening, development must be sought, and the pieces placed in a natural position where they will maintain the maximum of usefulness. In the middle game, the pieces should not be transferred to places from which they cannot easily return to another part of the field. In the end game, time-saving is the essence of the play."#,
        r#"Capablanca"#,
    ),
    (
        r#"Do not permit yourself to fall in love with the end-game play to the exclusion of entire games. It is well to have the whole story of how it happened; the complete play, not the denouement only. Do not embrace the rag-time and vaudeville of chess."#,
        r#"Emanuel Lasker"#,
    ),
    (
        r#"The art of treating the opening stage of the game correctly and without error is basically the art of using time efficiently."#,
        r#"Svetozar Gligoric"#,
    ),
    (
        r#"Where openings are concerned, chess masters are like a flock of sheep; everyone follows the first master’s example. Of course it is true that, as in everything, there are exceptions. It must always be remembered that White can hope only to obtain a positional advantage and not a game that is relatively easy to win."#,
        r#"Capablanca"#,
    ),
    (
        r#"In the beginning of the game ignore the search for combinations, abstain from violent moves, aim for small advantages, accumulate them, and only after these ends search for the combination"#,
        r#"and then with all the power of will and intellect, because then the combination must exist, however deeply hidden. – Emanuel Lasker"#,
    ),
    (
        r#"In order to make progress in chess, it is necessary to pay special attention to all the general principles, spending a little less time on the openings. Play the openings on the basis of your general knowledge of how to mobilize pieces and do not become involved in technicalities about whether the books recommend this or that move; to learn the openings by heart it is necessary to study a great number of books which, moreover, are sometimes wrong."#,
        r#"Capablanca"#,
    ),
    (
        r#"If the point of playing chess is as a battle of the intellect then most people would say that the memorization of other peoples ideas is something that is anathema to the spirit of chess."#,
        r#"Nigel Davies"#,
    ),
    (
        r#"Ordinarily men exercise their memory much more than their judgment."#,
        r#"Napoleon"#,
    ),
    (
        r#"One of the objectives of opening play is to try to surprise your opponent."#,
        r#"Edmar Mednis"#,
    ),
    (
        r#"If a chess statistician were to try and satisfy his curiosity over which stage of the game proved decisive in the majority of cases, he would certainly come to the conclusion that it is the middlegame that provides the most decisive stage."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"My forte was the middlegame. I had a good feeling for the critical moments of the play. This undoubtedly compensated for my lack of opening preparation and, possibly, not altogether perfect play in the endgame. In my games things often did not reach the endgame!"#,
        r#"Boris Spassky"#,
    ),
    (
        r#"The middle game, where the struggle is really fought, will take a variable number of moves, and will be named so until the certainty of mate for one of the two players is ninety percent."#,
        r#"Madame Flash, Je gagne aux éches, Marabout-Flash 1963"#,
    ),
    (
        r#"The middlegame I repeat is chess itself, chess with all its possibilities, its attacks, defences, sacrifices, etc."#,
        r#"Eugene Znosko-Borovsky"#,
    ),
    (
        r#"If a chess statistician were to try and satisfy his curiosity over which stage of the game proved decisive in the majority of cases, he would certainly come to the conclusion that it is the middlegame that provides the most decisive stage."#,
        r#"Alexander Kotov"#,
    ),
    (
        r#"I detest the endgame. A well-played game should be practically decided in the middlegame."#,
        r#"David Janowski"#,
    ),
    (
        r#"A thorough understanding of the typical mating continuations makes the most complicated sacrificial combinations leading up to them not only not difficult, but almost a matter of course."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"Books on the openings abound; nor are works on the end game wanting; but those on the middle game can be counted on the fingers of one hand."#,
        r#"Harry Golombek"#,
    ),
    (
        r#"It often happens that a player is so fond of his advantageous position that he is reluctant to transpose to a winning endgame."#,
        r#"Samuel Reshevsky"#,
    ),
    (
        r#"Even in the heat of a middlegame battle the master still has to bear in mind the outlines of a possible future ending."#,
        r#"David Bronstein"#,
    ),
    (
        r#"After a bad opening, there is hope for the middle game. After a bad middle game, there is hope for the endgame. But once you are in the endgame, the moment of truth has arrived."#,
        r#"Edmar Mednis"#,
    ),
    (
        r#"A player can sometimes afford the luxury of an inaccurate move, or even a definite error, in the opening or middlegame without necessarily obtaining a lost position. In the endgame … an error can be decisive, and we are rarely presented with a second chance."#,
        r#"Paul Keres"#,
    ),
    (
        r#"In the endgame, the most common errors, besides those resulting from ignorance of theory, are caused by either impatience, complacency, exhaustion, or all of the above."#,
        r#"Pal Benko"#,
    ),
    (
        r#"Lack of proper endgame technique allows many players to escape from lost positions, even without any spectacular play on their (opponent's) part."#,
        r#"Leonid Shamkovich"#,
    ),
    (
        r#"The endgame is an arena in which miraculous escapes are not uncommon."#,
        r#"Leonid Shamkovich"#,
    ),
    (
        r#"Ninety percent of the book variations have no great value, because either they contain mistakes or they are based on fallacious assumptions; just forget about the openings and spend all that time on the endings."#,
        r#"Jose Capablanca"#,
    ),
    (
        r#"Capablanca did not apply himself to opening theory (in which he never therefore achieved much), but delved deeply into the study of end-games and other simple positions which respond to technique rather than to imagination."#,
        r#"Max Euwe"#,
    ),
    (
        r#"In my own experience, the main benefits are often realized when the endgames you have studied never make it onto the board. Endgames often arise in variations, and it's important to develop a good 'feel' for which ones are likely to pose practical problems for the opponent. Likewise, the confidence to simplify into an inferior but tenable endgame safe in the knowledge that you know how to handle it is invaluable."#,
        r#"Luke McShane"#,
    ),
    (
        r#"The king, which during the opening and middlegame stage is often a burden because it has to be defended, becomes in the endgame a very important and aggressive piece, and the beginner should realize this, and utilize his king as much as possible."#,
        r#"Jose Capablanca"#,
    ),
    (
        r#"Endings of one rook and pawns are about the most common sort of endings arising on the chess board. Yet though they do occur so often, few have mastered them thoroughly. They are often of a very difficult nature, and sometimes while apparently very simple they are in reality extremely intricate."#,
        r#"Jose Capablanca"#,
    ),
    (
        r#"Even the best grandmasters in the world have had to work hard to acquire the technique of rook endings."#,
        r#"Paul Keres"#,
    ),
    (
        r#"Lack of patience is probably the most common reason for losing a game, or drawing games that should have been won."#,
        r#"Bent Larsen"#,
    ),
    (
        r#"Any experienced player knows how a change in the character of the play influences your psychological mood."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"Conform to the enemy's tactics until a favorable opportunity offers; then come forth and engage in a battle that shall prove decisive."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"Energy may be likened to the bending of a crossbow; decision, to the releasing of a trigger."#,
        r#"Sun Tzu"#,
    ),
    (r#"Never make a good move too soon."#, r#"James Mason"#),
    (
        r#"There is only one decisive victory: the last."#,
        r#"Karl von Clausewitz"#,
    ),
    (
        r#"The ability to create and to control the tension of battle is perhaps the principal attainment of the great player."#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"Move not unless you see an advantage; use not your troops unless there is something to be gained; fight not unless the position is critical."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"The more usual reason for adopting a strategy of limited aim is that of awaiting a change in the balance of force ... The essential condition of such a strategy is that the drain on him should be disproportionately greater than on oneself."#,
        r#"Sir Basil H. Liddell-Hart (Strategy, 1954)"#,
    ),
    (
        r#"Sometimes the hardest thing to do in a pressure situation is to allow the tension to persist. The temptation is to make a decision, any decision, even if it is an inferior choice."#,
        r#"Garry Kasparov"#,
    ),
    (
        r#"The psychological effects of having to hold a prospectless position for what might seem an infinite amount of time does nothing to aid the defender's concentration."#,
        r#"Michael Stean"#,
    ),
    (
        r#"There is nothing wrong with trying to exploit the natural human tendency to become impatient when forced to play a boring position."#,
        r#"Pal Benko"#,
    ),
    (
        r#"Emotional instability can be one of the factors giving rise to a failure by chess players in important duels. Under the influence of surging emotions (and not necessarily negative ones) we sometimes lose concentration and stop objectively evaluating the events that are taking place on the board."#,
        r#"Mark Dvoretsky"#,
    ),
    (
        r#"I had a slightly inferior endgame that probably should have been drawn, but Kortchnoi kept torturing me with little threats until finally, exhausted and exasperated, I made a losing mistake."#,
        r#"Pal Benko"#,
    ),
    (
        r#"The best indicator of a chess player's form is his ability to sense the climax of the game."#,
        r#"Boris Spassky"#,
    ),
    (
        r#"In the perfect Chess combination as in a first-rate short story, the whole plot and counter-plot should lead up to a striking finale, the interest not being allayed until the very last moment."#,
        r#"Yates and Winter"#,
    ),
    (
        r#"In chess, as in life, opportunity strikes but once."#,
        r#"David Bronstein"#,
    ),
    (
        r#"The true science of martial arts means practicing them in such a way that they will be useful at any time, and to teach them in such a way that they will be useful in all things."#,
        r#"Miyamoto Musashi"#,
    ),
    (
        r#"The chesse, of all games wherein is no bodily exercise, is mooste to be commended; for therein is right subtile engine, whereby the wytte is made more sharpe and remembrance quickened. And it is the more commendable and also more commodiouse if the players haue radde the moralization of the chesse, and whan they playe do think upon hit; whiche bokes be in englisshe. But they be very scarse, by cause fewe men do seeke in plaies for vertue or wisdome."#,
        r#"Sir Thomas Eliot (1531)"#,
    ),
    (
        r#"We are in truth but pieces on this chess board of life, which in the end we leave, only to drop one by one into the grave of nothingness. (c 1120)"#,
        r#"Omar Khayyam"#,
    ),
    (
        r#"When the Chess game is over, the Pawn and the King go back to the same box."#,
        r#"Irish proverb"#,
    ),
    (
        r#"No chess grandmaster is normal; they only differ in the extent of their madness."#,
        r#"Viktor Korchnoi."#,
    ),
    (
        r#"A Chess game is divided into three stages: the first, when you hope you have the advantage, the second when you believe that you have an advantage, and the third … when you know you're going to lose!"#,
        r#"Savielly Tartakower"#,
    ),
    (
        r#"Chess isn’t a game of speed, it is a game of speech through actions."#,
        r#"Matthew Selman (on the similarities of chess to a negotiation)"#,
    ),
    (
        r#"Let the perfectionist play postal."#,
        r#"GM Yasser Seirawan"#,
    ),
    (
        r#"You can ensure the safety of your defense if you only hold positions that cannot be attacked."#,
        r#"Sun Tzu"#,
    ),
    (
        r#"Modern chess is too much concerned with things like pawn structure. Forget it - checkmate ends the game."#,
        r#"Nigel Short"#,
    ),
    (
        r#"When you don’t know what to play, wait for an idea to come into your opponent’s mind. You may be sure that idea will be wrong."#,
        r#"Siegbert Tarrasch"#,
    ),
    (
        r#"The boy doesn't have a clue about chess, and there's no future at all for him in this profession."#,
        r#"Botvinnik, said about a young 12 year old boy named Anatoly Karpov"#,
    ),
];
