//
// jja: swiss army knife for chess file formats
// src/system.rs: External system interface (tty detection, invoke editor, ...)
//
// Copyright (c) 2023 Ali Polatel <alip@chesswob.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    fmt,
    fs::File,
    io::{self, stdin, stdout, BufWriter, Read, Write},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

use dialoguer::{Confirm, Editor, Password};
use indicatif::{ProgressBar, ProgressDrawTarget, ProgressStyle};
use is_terminal::IsTerminal;
use once_cell::sync::Lazy;
use sha2::{Digest, Sha256};

use crate::{quote::print_quote, tr};

/// An error enum for handling errors that may occur when editing a temporary file.
#[derive(Debug)]
pub enum EditTempfileError {
    /// An error variant indicating that the edited buffer is empty.
    EmptyBuffer,
    /// An error variant indicating that the edited contents are identical to the original
    /// contents.
    IdenticalContents,
    /// An error variant indicating that there was an input/output error when editing the file.
    InputOutputError(io::Error),
    /// An error variant indicating that there was an error spawning the editor process.
    EditorError(dialoguer::Error),
}

impl fmt::Display for EditTempfileError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            EditTempfileError::EmptyBuffer => write!(f, "{}", tr!("Empty buffer after editing")),
            EditTempfileError::IdenticalContents => {
                write!(f, "{}", tr!("Contents are identical after editing"))
            }
            EditTempfileError::InputOutputError(err) => {
                write!(
                    f,
                    "{}",
                    tr!("Input output error during edit: {}", format!("{err:?}"))
                )
            }
            EditTempfileError::EditorError(err) => {
                write!(
                    f,
                    "{}",
                    tr!("Editor error during edit: {}", format!("{err:?}"))
                )
            }
        }
    }
}

impl std::error::Error for EditTempfileError {}

/* TTY handling */
/// A global boolean variable indicating whether stdout is a TTY.
/// Initialized lazily with `std::io::stdout().is_terminal()`.
/// The system call will be executed only once, when `STDOUT_IS_TTY` is accessed for the first time.
pub static STDOUT_IS_TTY: Lazy<bool> = Lazy::new(|| stdout().is_terminal());

/// A global boolean variable indicating whether stdin is a TTY.
/// Initialized lazily with `std::io::stdin().is_terminal()`.
/// The system call will be executed only once, when `STDIN_IS_TTY` is accessed for the first time.
pub static STDIN_IS_TTY: Lazy<bool> = Lazy::new(|| stdin().is_terminal());

/// Progress bar handling
pub static DISPLAY_PROGRESS: Lazy<AtomicBool> = Lazy::new(|| AtomicBool::new(true));

/// Multithreading
pub static NPROC: Lazy<AtomicUsize> = Lazy::new(|| AtomicUsize::new(num_cpus::get()));

/// Number of threads as a string
pub static NPROC_STR: Lazy<String> =
    Lazy::new(|| NPROC.load(std::sync::atomic::Ordering::SeqCst).to_string());

/// `edit_tempfile` allows the user to edit a temporary file using their system's default text editor.
/// If standard input is not a TTY, then this function reads the contents from standard input
/// instead.
///
/// # Arguments
///
/// * `contents: Option<String>` - The initial content of the temporary file. Pass `Some(contents)`
///   to set the initial content, or `None` for an empty file.
/// * `extension: Option<String` - The file extension of the temporary file. Pass `Some(extension)`
///   to set the file extension, or `None` for the default extension, `.jja-tmp`.
///
/// # Returns
///
/// * `Result<String, EditTempFileError>` - Returns a `Result` containing a `String` with
///   the edited content of the temporary file if successful, or an error if there was an issue.
///
/// # Errors
///
/// This function will return an error if there is an issue creating the temporary file, invoking
/// the editor, or reading the edited content.
pub fn edit_tempfile(
    contents: Option<String>,
    extension: Option<String>,
) -> Result<String, EditTempfileError> {
    if !*STDIN_IS_TTY {
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .map_err(EditTempfileError::InputOutputError)?;
        return Ok(buf);
    }

    let mut editor = Editor::new();
    let editor = editor
        .require_save(true)
        .trim_newlines(false)
        .extension(&extension.unwrap_or(".jja-tmp".to_string()));
    let contents = contents.unwrap_or_default();

    let buf = if let Some(buf) = editor
        .edit(&contents)
        .map_err(EditTempfileError::EditorError)?
    {
        buf
    } else {
        if *STDOUT_IS_TTY {
            print_quote(None, false);
        }
        return Err(EditTempfileError::EmptyBuffer);
    };

    let mut hasher = Sha256::new();
    hasher.update(contents.as_bytes());
    let hash_orig = hasher.finalize();

    let mut hasher = Sha256::new();
    hasher.update(buf.as_bytes());
    let hash_data = hasher.finalize();

    if hash_orig == hash_data {
        if *STDOUT_IS_TTY {
            print_quote(None, false);
        }
        return Err(EditTempfileError::IdenticalContents);
    }

    Ok(buf)
}

#[cfg(unix)]
/// Gets the current user's username on Unix systems.
///
/// # Errors
/// Returns an error if the user information cannot be retrieved.
pub fn get_username() -> Result<String, Box<dyn std::error::Error>> {
    use nix::unistd::{getuid, User};

    let user = User::from_uid(getuid())?;
    let username = match user {
        Some(u) => {
            let gecos_str = u.gecos.to_string_lossy().into_owned();
            let name = gecos_str.split(',').next().unwrap_or_default();
            if name.is_empty() {
                u.name
            } else {
                name.to_owned()
            }
        }
        None => return Err(tr!("Failed to get user information").into()),
    };

    Ok(username)
}

#[cfg(windows)]
/// Gets the current user's username on Windows systems.
///
/// # Errors
/// Returns an error if the user information cannot be retrieved.
pub fn get_username() -> Result<String, Box<dyn std::error::Error>> {
    use username::get_user_name;
    get_user_name().map_err(|e| e.into())
}

/// Creates and returns a progress bar with a specified size.
pub fn get_progress_bar(size: u64) -> ProgressBar {
    if !DISPLAY_PROGRESS.load(std::sync::atomic::Ordering::SeqCst) {
        return ProgressBar::hidden();
    }

    let st = ProgressStyle::default_bar()
        .template(concat!(
            "{msg:<15.bold.magenta}",
            " [{pos:.bold.yellow}/{len:.bold.green}]",
            " {per_sec:.bold.green}",
            " [{wide_bar:.cyan/blue}]",
            " [{elapsed_precise:.yellow}] ETA {eta_precise}"
        ))
        .expect(&tr!("Error in progress bar template, please report a bug!"))
        .progress_chars("=>-");

    let pb = ProgressBar::new(size);
    pb.set_style(st);
    pb.set_draw_target(ProgressDrawTarget::stderr_with_hz(1));

    pb
}

/// Creates and returns a progress spinner.
pub fn get_progress_spinner() -> ProgressBar {
    if !DISPLAY_PROGRESS.load(std::sync::atomic::Ordering::SeqCst) {
        return ProgressBar::hidden();
    }

    let st = ProgressStyle::default_spinner()
        .template(concat!(
            "{msg:<15.bold.magenta}",
            " [{pos:.bold.yellow}/?]",
            " {per_sec:.bold.green}",
            " [{elapsed_precise:.yellow}]"
        ))
        .expect(&tr!(
            "Error in progress spinner template, please report a bug!"
        ))
        .tick_chars("-\\|/x");

    let pb = ProgressBar::new_spinner();
    pb.set_style(st);
    pb.set_draw_target(ProgressDrawTarget::stderr_with_hz(1));

    pb
}

/// Reads a line from standard input without the line ending, `None` at end of input.
fn read_stdin_line() -> io::Result<Option<String>> {
    let mut line = String::new();
    if stdin().read_line(&mut line)? == 0 {
        return Ok(None);
    }
    let len = line.trim_end_matches(['\r', '\n']).len();
    line.truncate(len);
    Ok(Some(line))
}

/// Asks for a password with `prompt`.
///
/// If standard input is not a TTY, the password is read from its first line.
pub fn prompt_password(prompt: &str) -> io::Result<String> {
    if !*STDIN_IS_TTY {
        return read_stdin_line()?.ok_or_else(|| {
            io::Error::new(io::ErrorKind::UnexpectedEof, tr!("No password given."))
        });
    }
    Password::new()
        .with_prompt(prompt)
        .allow_empty_password(true)
        .interact()
        .map_err(io::Error::other)
}

/// Asks a yes or no question with `prompt`, the default answer is no.
///
/// If standard input is not a TTY, the answer is read from its first line.
pub fn prompt_confirm(prompt: &str) -> io::Result<bool> {
    if !*STDIN_IS_TTY {
        eprintln!("{} [y/N]", prompt);
        return Ok(
            read_stdin_line()?.is_some_and(|answer| answer.trim_start().starts_with(['y', 'Y']))
        );
    }
    Confirm::new()
        .with_prompt(prompt)
        .default(false)
        .interact()
        .map_err(io::Error::other)
}

/// Returns a reader for `file` which decompresses its input based on the extension `ext`.
///
/// The extensions `bz2`, `gz`, `lz4`, `xz` and `zst` select the respective compression
/// format, any other extension reads the input uncompressed.
pub fn compressed_reader(file: File, ext: &str) -> io::Result<Box<dyn Read + Send>> {
    let file = io::BufReader::with_capacity(1 << 20, file);
    Ok(if ext.eq_ignore_ascii_case("zst") {
        Box::new(zstd::Decoder::with_buffer(file)?)
    } else if ext.eq_ignore_ascii_case("bz2") {
        Box::new(bzip2::bufread::MultiBzDecoder::new(file))
    } else if ext.eq_ignore_ascii_case("xz") {
        Box::new(xz2::bufread::XzDecoder::new_multi_decoder(file))
    } else if ext.eq_ignore_ascii_case("gz") {
        Box::new(flate2::bufread::MultiGzDecoder::new(file))
    } else if ext.eq_ignore_ascii_case("lz4") {
        Box::new(lz4::Decoder::new(file)?)
    } else {
        Box::new(file)
    })
}

/// A file writer which compresses its output based on the extension of the file.
///
/// The extensions `bz2`, `gz`, `lz4`, `xz` and `zst` select the respective compression
/// format, any other extension writes the output uncompressed. The `xz` and `zst` formats
/// compress using `NPROC` threads.
pub enum CompressedWriter {
    /// Uncompressed output.
    Plain(BufWriter<File>),
    /// Bzip2 compressed output.
    Bzip2(bzip2::write::BzEncoder<BufWriter<File>>),
    /// Gzip compressed output.
    Gzip(flate2::write::GzEncoder<BufWriter<File>>),
    /// LZ4 compressed output.
    Lz4(lz4::Encoder<BufWriter<File>>),
    /// XZ compressed output.
    Xz(xz2::write::XzEncoder<BufWriter<File>>),
    /// Zstandard compressed output.
    Zstd(zstd::Encoder<'static, BufWriter<File>>),
}

impl CompressedWriter {
    /// Creates a new writer for `file`, compressing with the format named by `ext`.
    pub fn new(file: File, ext: &str) -> io::Result<Self> {
        let file = BufWriter::new(file);
        Ok(if ext.eq_ignore_ascii_case("bz2") {
            Self::Bzip2(bzip2::write::BzEncoder::new(
                file,
                bzip2::Compression::default(),
            ))
        } else if ext.eq_ignore_ascii_case("gz") {
            Self::Gzip(flate2::write::GzEncoder::new(
                file,
                flate2::Compression::default(),
            ))
        } else if ext.eq_ignore_ascii_case("lz4") {
            Self::Lz4(lz4::EncoderBuilder::new().build(file)?)
        } else if ext.eq_ignore_ascii_case("xz") {
            let stream = xz2::stream::MtStreamBuilder::new()
                .threads(u32::try_from(NPROC.load(Ordering::Relaxed)).unwrap_or(1))
                .preset(6)
                .check(xz2::stream::Check::Crc64)
                .encoder()
                .map_err(io::Error::from)?;
            Self::Xz(xz2::write::XzEncoder::new_stream(file, stream))
        } else if ext.eq_ignore_ascii_case("zst") {
            let mut encoder = zstd::Encoder::new(file, 0)?;
            encoder.multithread(u32::try_from(NPROC.load(Ordering::Relaxed)).unwrap_or(1))?;
            Self::Zstd(encoder)
        } else {
            Self::Plain(file)
        })
    }

    /// Finishes the compressed stream and flushes all output to the file.
    ///
    /// Dropping the writer without calling this function may result in a truncated file.
    pub fn finish(self) -> io::Result<()> {
        let mut file = match self {
            Self::Plain(file) => file,
            Self::Bzip2(encoder) => encoder.finish()?,
            Self::Gzip(encoder) => encoder.finish()?,
            Self::Lz4(encoder) => {
                let (file, result) = encoder.finish();
                result?;
                file
            }
            Self::Xz(encoder) => encoder.finish()?,
            Self::Zstd(encoder) => encoder.finish()?,
        };
        file.flush()
    }
}

impl Write for CompressedWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Self::Plain(file) => file.write(buf),
            Self::Bzip2(encoder) => encoder.write(buf),
            Self::Gzip(encoder) => encoder.write(buf),
            Self::Lz4(encoder) => encoder.write(buf),
            Self::Xz(encoder) => encoder.write(buf),
            Self::Zstd(encoder) => encoder.write(buf),
        }
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        match self {
            Self::Plain(file) => file.write_all(buf),
            Self::Bzip2(encoder) => encoder.write_all(buf),
            Self::Gzip(encoder) => encoder.write_all(buf),
            Self::Lz4(encoder) => encoder.write_all(buf),
            Self::Xz(encoder) => encoder.write_all(buf),
            Self::Zstd(encoder) => encoder.write_all(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Plain(file) => file.flush(),
            Self::Bzip2(encoder) => encoder.flush(),
            Self::Gzip(encoder) => encoder.flush(),
            Self::Lz4(encoder) => encoder.flush(),
            Self::Xz(encoder) => encoder.flush(),
            Self::Zstd(encoder) => encoder.flush(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};

    use super::*;

    #[test]
    fn test_compressed_writer_roundtrip() {
        let data: Vec<u8> = (0..1_000_000u32)
            .flat_map(|i| (i % 251).to_le_bytes())
            .collect();
        let dir = tempfile::tempdir().unwrap();
        for ext in ["pgn", "bz2", "gz", "lz4", "xz", "zst"] {
            let path = dir.path().join(format!("test.{ext}"));
            let mut writer = CompressedWriter::new(File::create(&path).unwrap(), ext).unwrap();
            writer.write_all(&data).unwrap();
            writer.finish().unwrap();

            let file = File::open(&path).unwrap();
            let mut reader: Box<dyn Read> = match ext {
                "bz2" => Box::new(bzip2::read::MultiBzDecoder::new(file)),
                "gz" => Box::new(flate2::read::GzDecoder::new(file)),
                "lz4" => Box::new(lz4::Decoder::new(file).unwrap()),
                "xz" => Box::new(xz2::read::XzDecoder::new(file)),
                "zst" => Box::new(zstd::Decoder::new(file).unwrap()),
                _ => Box::new(file),
            };
            let mut decoded = Vec::new();
            reader.read_to_end(&mut decoded).unwrap();
            assert!(decoded == data, "{ext} roundtrip mismatch");
        }
    }
}
