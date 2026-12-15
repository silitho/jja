//
// jja: swiss army knife for chess file formats
// src/cbv.rs: ChessBase archives (cbv, cbz)
//
// Copyright (c) 2026 Ali Polatel <alip@chesswob.org>
// Based in part upon uncbv which is:
//     Copyright (C) 2016 Boucher, Antoni <bouanto@zoho.com>
//     Licensed under the GNU General Public License, version 3 or later.
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! ChessBase archives, aka `cbv`, and encrypted ChessBase archives, aka `cbz`.
//!
//! A `cbv` file starts with a header and a list of entries, each giving the name, the
//! compressed size and the uncompressed size of a file. The data of the files follows in
//! the same order. The data of a file is split into blocks, each of which may be Huffman
//! encoded and LZ compressed. A `cbz` file is a `cbv` file encrypted with DES in ECB mode
//! using a key derived from a password.

use std::{
    borrow::Cow,
    io::{self, Error, ErrorKind, Read, Write},
    path::{Component, Path},
};

use des::{
    cipher::{generic_array::GenericArray, BlockDecrypt, KeyInit},
    Des,
};

use crate::{cbh::decode_cp1252, tr};

/// Magic number at the start of a `cbv` file.
pub const CBV_MAGIC: [u8; 2] = [0x08, 0x00];
/// Length of the `cbv` file header.
pub const CBV_HEADER_LENGTH: usize = 8;
/// Length of the NUL padded file name field of an entry.
pub const CBV_NAME_LENGTH: usize = 132;
/// Minimum length of an entry: the file name, the compressed size and the uncompressed size.
pub const CBV_ENTRY_MIN_LENGTH: usize = CBV_NAME_LENGTH + 8;
/// Length of the DES key and block used by `cbz` files.
pub const CBZ_BLOCK_LENGTH: usize = 8;

/// The block is LZ compressed.
const BLOCK_COMPRESSED: u8 = 0x01;
/// The block is Huffman encoded.
const BLOCK_HUFFMAN: u8 = 0x02;

/// A file stored in a `ChessBase` archive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CbvEntry {
    /// Relative path of the file, with `/` as the separator.
    pub name: String,
    /// Size of the file data in the archive.
    pub compressed_size: u32,
    /// Size of the extracted file.
    pub size: u32,
}

impl CbvEntry {
    /// Returns true if the name is a relative path which can not point outside of the
    /// directory it is extracted to.
    pub fn is_safe(&self) -> bool {
        !self.name.is_empty()
            && Path::new(&self.name)
                .components()
                .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
    }
}

/// A reader of a `ChessBase` archive.
///
/// The files are stored in the order of the entries, and they must be unpacked in this order
/// as the archive is read as a stream.
pub struct CbvArchive<R: Read> {
    reader: R,
    /// Files stored in the archive.
    pub entries: Vec<CbvEntry>,
    next: usize,
}

impl<R: Read> CbvArchive<R> {
    /// Reads the header and the entries of the archive from `reader`.
    pub fn new(mut reader: R) -> Result<Self, Error> {
        let mut header = [0u8; CBV_HEADER_LENGTH];
        reader.read_exact(&mut header).map_err(not_cbv)?;
        if !is_cbv_header(&header) {
            return Err(not_cbv(Error::from(ErrorKind::InvalidData)));
        }
        let count = usize::from(u16::from_le_bytes([header[2], header[3]]));
        let length = usize::from(header[4]);
        if length < CBV_ENTRY_MIN_LENGTH {
            return Err(Error::new(
                ErrorKind::InvalidData,
                tr!("Invalid CBV entry length {}.", length),
            ));
        }

        let mut record = vec![0u8; length];
        let mut entries = Vec::with_capacity(count);
        for _ in 0..count {
            reader.read_exact(&mut record)?;
            let name = &record[..CBV_NAME_LENGTH];
            let name = &name[..name.iter().position(|&b| b == 0).unwrap_or(name.len())];
            let size = |offset: usize| -> Result<u32, Error> {
                let size = i32::from_le_bytes(
                    record[offset..offset + 4]
                        .try_into()
                        .expect("4 bytes slice"),
                );
                u32::try_from(size).map_err(|_| {
                    Error::new(
                        ErrorKind::InvalidData,
                        tr!("Invalid CBV file size {}.", size),
                    )
                })
            };
            entries.push(CbvEntry {
                name: decode_cp1252(name).replace('\\', "/"),
                compressed_size: size(CBV_NAME_LENGTH)?,
                size: size(CBV_NAME_LENGTH + 4)?,
            });
        }

        Ok(Self {
            reader,
            entries,
            next: 0,
        })
    }

    /// Unpacks the file at `index` into `output`, returns the size of the file.
    ///
    /// The files must be unpacked in order: `index` must be the index of the file following
    /// the one unpacked last.
    pub fn unpack<W: Write>(&mut self, index: usize, output: &mut W) -> Result<u64, Error> {
        if index != self.next || index >= self.entries.len() {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                tr!("CBV files must be unpacked in order."),
            ));
        }
        self.next += 1;
        let entry = &self.entries[index];

        let mut remaining = u64::from(entry.compressed_size);
        let mut written = 0u64;
        let mut block = Vec::new();
        while remaining > 0 {
            let mut head = [0u8; 4];
            if remaining < head.len() as u64 {
                return Err(corrupt(&entry.name));
            }
            self.reader.read_exact(&mut head)?;
            /* The two bytes after the block size are unknown. */
            let size = u16::from_le_bytes([head[0], head[1]]);
            remaining -= head.len() as u64;
            if size == 0 || u64::from(size) > remaining {
                return Err(corrupt(&entry.name));
            }
            remaining -= u64::from(size);

            block.resize(usize::from(size), 0);
            self.reader.read_exact(&mut block)?;
            let data = decode_block(&block).ok_or_else(|| corrupt(&entry.name))?;
            output.write_all(&data)?;
            written += data.len() as u64;
        }

        if written != u64::from(entry.size) {
            return Err(Error::new(
                ErrorKind::InvalidData,
                tr!(
                    "CBV file `{}' has size {}, expected {}.",
                    entry.name,
                    written,
                    entry.size
                ),
            ));
        }
        Ok(written)
    }
}

/// A reader which decrypts a `cbz` file into a `cbv` file.
pub struct CbzReader<R: Read> {
    reader: R,
    cipher: Des,
    block: [u8; CBZ_BLOCK_LENGTH],
    pos: usize,
}

impl<R: Read> CbzReader<R> {
    /// Creates a new reader which decrypts `reader` with `password`.
    ///
    /// The password is not verified, check the header of the decrypted archive.
    pub fn new(reader: R, password: &str) -> Result<Self, Error> {
        let key = cbz_key(password.as_bytes()).ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidInput,
                tr!("CBZ password must not be empty."),
            )
        })?;
        Ok(Self {
            reader,
            cipher: Des::new(GenericArray::from_slice(&key)),
            block: [0u8; CBZ_BLOCK_LENGTH],
            pos: CBZ_BLOCK_LENGTH,
        })
    }
}

impl<R: Read> Read for CbzReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        if self.pos == CBZ_BLOCK_LENGTH {
            let mut len = 0;
            while len < CBZ_BLOCK_LENGTH {
                match self.reader.read(&mut self.block[len..]) {
                    Ok(0) => break,
                    Ok(n) => len += n,
                    Err(e) if e.kind() == ErrorKind::Interrupted => {}
                    Err(e) => return Err(e),
                }
            }
            match len {
                0 => return Ok(0),
                CBZ_BLOCK_LENGTH => {}
                _ => {
                    return Err(Error::new(
                        ErrorKind::UnexpectedEof,
                        tr!("CBZ file size is not a multiple of {}.", CBZ_BLOCK_LENGTH),
                    ))
                }
            }
            self.cipher
                .decrypt_block(GenericArray::from_mut_slice(&mut self.block));
            self.pos = 0;
        }
        let n = buf.len().min(CBZ_BLOCK_LENGTH - self.pos);
        buf[..n].copy_from_slice(&self.block[self.pos..self.pos + n]);
        self.pos += n;
        Ok(n)
    }
}

/// Returns true if `header` starts like a `cbv` file.
///
/// With a `cbz` file, this tells whether the password is right.
pub fn is_cbv_header(header: &[u8]) -> bool {
    header.starts_with(&CBV_MAGIC)
}

/// Derives the DES key of a `cbz` file from `password`, `None` if the password is empty.
///
/// A password shorter than the key is repeated, a longer one is folded into the key.
pub fn cbz_key(password: &[u8]) -> Option<[u8; CBZ_BLOCK_LENGTH]> {
    if password.is_empty() {
        return None;
    }
    let mut key = [0u8; CBZ_BLOCK_LENGTH];
    if password.len() > CBZ_BLOCK_LENGTH {
        for (i, &b) in password.iter().enumerate() {
            let k = &mut key[i % CBZ_BLOCK_LENGTH];
            *k = k.wrapping_mul(2) ^ b;
        }
    } else {
        for (i, k) in key.iter_mut().enumerate() {
            *k = password[i % password.len()];
        }
    }
    Some(key)
}

/// Decodes a block of file data, `None` if it is corrupt.
///
/// The first byte holds the flags, the rest is Huffman encoded and LZ compressed as told
/// by the flags, in this order.
pub fn decode_block(block: &[u8]) -> Option<Cow<'_, [u8]>> {
    let (&flags, data) = block.split_first()?;
    if flags & !(BLOCK_COMPRESSED | BLOCK_HUFFMAN) != 0 {
        return None;
    }
    let data = if flags & BLOCK_HUFFMAN != 0 {
        Cow::Owned(huffman_decode(data)?)
    } else {
        Cow::Borrowed(data)
    };
    if flags & BLOCK_COMPRESSED != 0 {
        Some(Cow::Owned(lz_decompress(&data)?))
    } else {
        Some(data)
    }
}

/// Decodes Huffman encoded `data`, `None` if it is corrupt.
///
/// The data starts with the decoded size as a big endian 16 bit number, followed by a
/// bitstream holding the code of each of the 256 byte values, as a four bit length and the
/// code itself, followed by the encoded bytes.
pub fn huffman_decode(data: &[u8]) -> Option<Vec<u8>> {
    let size = usize::from(u16::from_be_bytes([*data.first()?, *data.get(1)?]));
    let mut bits = BitReader::new(&data[2..]);

    let mut tree = HuffmanTree::new();
    for value in 0..=u8::MAX {
        let length = bits.read(4)? as u8;
        let code = bits.read(length)?;
        tree.insert(code, length, value);
    }

    let mut output = Vec::with_capacity(size);
    while output.len() < size {
        let mut node = 0;
        let value = loop {
            if let Some(value) = tree.nodes[node].value {
                break value;
            }
            node = tree.nodes[node].next[usize::from(bits.bit()?)];
            if node == 0 {
                return None;
            }
        };
        output.push(value);
    }
    Some(output)
}

/// Decompresses LZ compressed `data`, `None` if it is corrupt.
///
/// The data is a sequence of groups of 16 items, each group starts with a little endian 16
/// bit number whose bits, starting from the highest, tell whether the item is a literal
/// byte or a code. The high four bits of the first byte of a code select its kind, the low
/// four bits are a part of its length or offset:
///
/// - `0`: a run of `low + 3` copies of the next byte.
/// - `1`: a run of `low + (next << 4) + 0x13` copies of the byte after next.
/// - `2`: a copy of `byte after next + 0x10` bytes from `low + (next << 4) + 3` bytes back.
/// - otherwise: a copy of `high` bytes from `low + (next << 4) + 3` bytes back.
pub fn lz_decompress(mut data: &[u8]) -> Option<Vec<u8>> {
    let mut output = Vec::with_capacity(data.len() * 2);
    while !data.is_empty() {
        let mut flags = u16::from_le_bytes([*data.first()?, *data.get(1)?]);
        data = &data[2..];
        for _ in 0..16 {
            if data.is_empty() {
                break;
            }
            let used = if flags & 0x8000 == 0 {
                output.push(data[0]);
                1
            } else {
                let high = usize::from(data[0] >> 4);
                let low = usize::from(data[0] & 0x0f);
                let next = usize::from(*data.get(1)?);
                match high {
                    0 => {
                        output.resize(output.len() + low + 3, data[1]);
                        2
                    }
                    1 => {
                        let byte = *data.get(2)?;
                        output.resize(output.len() + low + (next << 4) + 0x13, byte);
                        3
                    }
                    _ => {
                        let offset = low + (next << 4) + 3;
                        let (length, used) = if high == 2 {
                            (usize::from(*data.get(2)?) + 0x10, 3)
                        } else {
                            (high, 2)
                        };
                        let start = output.len().checked_sub(offset)?;
                        /* Byte by byte, the copy may overlap its own output. */
                        for i in start..start + length {
                            output.push(output[i]);
                        }
                        used
                    }
                }
            };
            data = &data[used..];
            flags <<= 1;
        }
    }
    Some(output)
}

/// Returns the error for a corrupt file in a `cbv` archive.
fn corrupt(name: &str) -> Error {
    Error::new(
        ErrorKind::InvalidData,
        tr!("CBV file `{}' is corrupt.", name),
    )
}

/// Returns the error for an input which is not a `cbv` archive.
fn not_cbv(error: Error) -> Error {
    if error.kind() == ErrorKind::UnexpectedEof || error.kind() == ErrorKind::InvalidData {
        Error::new(ErrorKind::InvalidData, tr!("Not a CBV file."))
    } else {
        error
    }
}

/// A reader of a bitstream, highest bit first.
struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    /// Reads a single bit, `None` at the end of the data.
    fn bit(&mut self) -> Option<u8> {
        let byte = *self.data.get(self.pos / 8)?;
        let bit = (byte >> (7 - self.pos % 8)) & 1;
        self.pos += 1;
        Some(bit)
    }

    /// Reads a number of `count` bits, at most 16.
    fn read(&mut self, count: u8) -> Option<u16> {
        let mut value = 0u16;
        for _ in 0..count {
            value = (value << 1) | u16::from(self.bit()?);
        }
        Some(value)
    }
}

/// A node of a Huffman tree.
#[derive(Clone, Copy, Default)]
struct HuffmanNode {
    /// Indexes of the children for the bits zero and one, zero if there is none.
    next: [usize; 2],
    /// The decoded byte if the node is a leaf.
    value: Option<u8>,
}

/// A Huffman tree, the root is the first node.
struct HuffmanTree {
    nodes: Vec<HuffmanNode>,
}

impl HuffmanTree {
    fn new() -> Self {
        Self {
            nodes: vec![HuffmanNode::default()],
        }
    }

    /// Inserts `value` with the `code` of `length` bits, a zero length code is not used.
    fn insert(&mut self, code: u16, length: u8, value: u8) {
        if length == 0 {
            return;
        }
        let mut node = 0;
        for shift in (0..length).rev() {
            let bit = usize::from((code >> shift) & 1);
            if self.nodes[node].next[bit] == 0 {
                self.nodes.push(HuffmanNode::default());
                self.nodes[node].next[bit] = self.nodes.len() - 1;
            }
            node = self.nodes[node].next[bit];
        }
        self.nodes[node].value = Some(value);
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};

    use super::*;

    fn sample(name: &str) -> String {
        format!("{}/samples/cbv/{}", env!("CARGO_MANIFEST_DIR"), name)
    }

    fn unpack_all<R: Read>(archive: &mut CbvArchive<R>) -> Vec<(String, Vec<u8>)> {
        (0..archive.entries.len())
            .map(|index| {
                let mut data = Vec::new();
                archive.unpack(index, &mut data).expect("unpack");
                (archive.entries[index].name.clone(), data)
            })
            .collect()
    }

    fn assert_small<R: Read>(mut archive: CbvArchive<R>) {
        let files = unpack_all(&mut archive);
        assert_eq!(files.len(), 12);
        for (name, data) in files {
            let expected = fs::read(sample(&format!("small/{}", name))).expect("expected file");
            assert_eq!(data, expected, "{}", name);
        }
    }

    #[test]
    fn test_cbz_key() {
        assert_eq!(cbz_key(b""), None);
        assert_eq!(cbz_key(b"pass"), Some(*b"passpass"));
        assert_eq!(cbz_key(b"abc"), Some(*b"abcabcab"));
        assert_eq!(cbz_key(b"password"), Some(*b"password"));
        let mut key = [0u8; 8];
        for (i, &b) in b"my long password".iter().enumerate() {
            key[i % 8] = key[i % 8].wrapping_mul(2) ^ b;
        }
        assert_eq!(cbz_key(b"my long password"), Some(key));
    }

    #[test]
    fn test_lz_decompress() {
        /* Literals only, the group ends with the data. */
        assert_eq!(
            lz_decompress(&[0x00, 0x00, b'a', b'b']),
            Some(b"ab".to_vec())
        );
        /* Run of 3 + 1 bytes. */
        assert_eq!(
            lz_decompress(&[0x00, 0x80, 0x01, b'x']),
            Some(b"xxxx".to_vec())
        );
        /* Run of 0x13 + 2 + (1 << 4) bytes. */
        assert_eq!(
            lz_decompress(&[0x00, 0x80, 0x12, 0x01, b'y']),
            Some(vec![b'y'; 0x13 + 2 + 0x10])
        );
        /* Three literals, then a copy of three bytes from three bytes back. */
        assert_eq!(
            lz_decompress(&[0x00, 0x10, b'a', b'b', b'c', 0x30, 0x00]),
            Some(b"abcabc".to_vec())
        );
        /* An overlapping copy. */
        assert_eq!(
            lz_decompress(&[0x00, 0x10, b'a', b'b', b'c', 0x50, 0x00]),
            Some(b"abcabcab".to_vec())
        );
        /* Truncated input and a reference before the start of the output. */
        assert_eq!(lz_decompress(&[0x00]), None);
        assert_eq!(lz_decompress(&[0x00, 0x80, 0x01]), None);
        assert_eq!(lz_decompress(&[0x00, 0x80, 0x30, 0x00]), None);
    }

    #[test]
    fn test_huffman_decode() {
        /* Codes `0` for 'a', `1` for 'b', no code for the other bytes. */
        let mut bits = Vec::new();
        for value in 0..=u8::MAX {
            match value {
                b'a' => bits.extend([0, 0, 0, 1, 0]),
                b'b' => bits.extend([0, 0, 0, 1, 1]),
                _ => bits.extend([0, 0, 0, 0]),
            }
        }
        bits.extend([0, 1, 1, 0]);
        let mut data = vec![0x00, 0x04];
        for chunk in bits.chunks(8) {
            let mut byte = 0u8;
            for (i, &bit) in chunk.iter().enumerate() {
                byte |= bit << (7 - i);
            }
            data.push(byte);
        }
        assert_eq!(huffman_decode(&data), Some(b"abba".to_vec()));
        data[1] = 0xff;
        assert_eq!(huffman_decode(&data), None);
    }

    #[test]
    fn test_cbv_unpack() {
        let archive =
            CbvArchive::new(File::open(sample("small.cbv")).expect("open")).expect("archive");
        assert!(archive.entries.iter().all(CbvEntry::is_safe));
        assert!(archive.entries.iter().any(|e| e.name == "small.cbh"));
        assert_small(archive);
    }

    #[test]
    fn test_cbz_unpack() {
        for (name, password) in [
            ("small.cbz", "password"),
            ("small2.cbz", "pass"),
            ("small3.cbz", "my long password"),
        ] {
            let file = File::open(sample(name)).expect("open");
            let reader = CbzReader::new(io::BufReader::new(file), password).expect("reader");
            assert_small(CbvArchive::new(reader).expect("archive"));
        }
    }

    #[test]
    fn test_cbz_decrypt() {
        let file = File::open(sample("small.cbz")).expect("open");
        let mut reader = CbzReader::new(file, "password").expect("reader");
        let mut data = Vec::new();
        reader.read_to_end(&mut data).expect("decrypt");
        assert!(is_cbv_header(&data));
        assert_eq!(
            data,
            fs::read(sample("decrypted_small.cbv")).expect("expected file")
        );
    }

    #[test]
    fn test_cbz_wrong_password() {
        let file = File::open(sample("small.cbz")).expect("open");
        let reader = CbzReader::new(file, "wrong").expect("reader");
        assert!(CbvArchive::new(reader).is_err());
    }

    #[test]
    fn test_cbv_entry_is_safe() {
        let entry = |name: &str| CbvEntry {
            name: name.to_string(),
            compressed_size: 0,
            size: 0,
        };
        assert!(entry("a/b.cbh").is_safe());
        assert!(entry("./a.cbh").is_safe());
        assert!(!entry("").is_safe());
        assert!(!entry("../a.cbh").is_safe());
        assert!(!entry("a/../../b.cbh").is_safe());
        assert!(!entry("/etc/passwd").is_safe());
    }
}
