use std::collections::BTreeMap;
use std::ops::Range;
use std::rc::Rc;

use crate::abi::{Errno, Kind, opening};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Node(usize);

impl Node {
    pub(crate) fn number(self) -> u64 {
        self.0 as u64 + 1
    }
}

#[derive(Debug, Clone)]
pub struct Contents {
    bytes: Rc<Vec<u8>>,
    part: Option<Range<usize>>,
}

impl From<Vec<u8>> for Contents {
    fn from(bytes: Vec<u8>) -> Self {
        Self { bytes: bytes.into(), part: None }
    }
}

impl Contents {
    pub fn part(&self, part: Range<usize>) -> Self {
        Self { bytes: Rc::clone(&self.bytes), part: Some(part) }
    }

    pub fn bytes(&self) -> &[u8] {
        match &self.part {
            Some(part) => self.bytes.get(part.clone()).unwrap_or_default(),
            None => &self.bytes,
        }
    }

    fn bytes_mut(&mut self) -> &mut Vec<u8> {
        if self.part.is_some() {
            *self = self.bytes().to_vec().into();
        }
        Rc::make_mut(&mut self.bytes)
    }
}

#[derive(Debug, Clone)]
enum Entry {
    File(Contents),
    Directory { parent: Node, children: BTreeMap<String, Node> },
}

#[derive(Debug, Clone)]
pub struct Files {
    entries: Vec<Entry>,
    most_bytes: usize,
}

struct Place<'a> {
    directory: Node,
    name: &'a str,
    node: Option<Node>,
    must_be_directory: bool,
}

type Found<T> = Result<T, Errno>;

fn parts(path: &str) -> Found<Vec<&str>> {
    if path.starts_with('/') {
        return Err(Errno::NotCapable);
    }
    if path.contains('\0') {
        return Err(Errno::Invalid);
    }
    let mut parts = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => drop(parts.pop().ok_or(Errno::NotCapable)?),
            name => parts.push(name),
        }
    }
    Ok(parts)
}

impl Files {
    pub(crate) const ROOT: Node = Node(0);

    pub fn new(most_bytes: usize) -> Self {
        Self { entries: vec![Entry::Directory { parent: Self::ROOT, children: BTreeMap::new() }], most_bytes }
    }

    pub fn put(&mut self, path: &str, contents: impl Into<Contents>) {
        let node = self.unnamed(contents.into());
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
        let folder = self.folder(folder);
        self.name(folder, name, node);
    }

    fn folder(&mut self, path: &str) -> Node {
        path.split('/').filter(|part| !part.is_empty()).fold(Self::ROOT, |at, part| {
            let known = self.children(at).ok().and_then(|children| children.get(part).copied());
            known.filter(|&node| self.kind(node) == Kind::Directory).unwrap_or_else(|| {
                let made = self.add(Entry::Directory { parent: at, children: BTreeMap::new() });
                self.name(at, part, made);
                made
            })
        })
    }

    pub fn get(&self, path: &str) -> Option<&[u8]> {
        self.read(self.find(Self::ROOT, path).ok()?, 0, usize::MAX).ok()
    }

    pub(crate) fn unnamed(&mut self, contents: Contents) -> Node {
        self.add(Entry::File(contents))
    }

    fn add(&mut self, entry: Entry) -> Node {
        self.entries.push(entry);
        Node(self.entries.len() - 1)
    }

    fn children(&self, node: Node) -> Found<&BTreeMap<String, Node>> {
        match self.entries.get(node.0) {
            Some(Entry::Directory { children, .. }) => Ok(children),
            _ => Err(Errno::NotDirectory),
        }
    }

    fn name(&mut self, directory: Node, name: &str, node: Node) {
        if let Some(Entry::Directory { children, .. }) = self.entries.get_mut(directory.0) {
            children.insert(name.into(), node);
        }
        if let Some(Entry::Directory { parent, .. }) = self.entries.get_mut(node.0) {
            *parent = directory;
        }
    }

    fn forget(&mut self, place: &Place) {
        if let Some(Entry::Directory { children, .. }) = self.entries.get_mut(place.directory.0) {
            children.remove(place.name);
        }
    }

    pub(crate) fn kind(&self, node: Node) -> Kind {
        if self.children(node).is_ok() { Kind::Directory } else { Kind::File }
    }

    fn walk(&self, from: Node, parts: &[&str]) -> Found<Node> {
        parts.iter().try_fold(from, |at, &part| self.children(at)?.get(part).copied().ok_or(Errno::NotFound))
    }

    pub(crate) fn find(&self, from: Node, path: &str) -> Found<Node> {
        let node = self.walk(from, &parts(path)?)?;
        if path.ends_with('/') && self.kind(node) != Kind::Directory { Err(Errno::NotDirectory) } else { Ok(node) }
    }

    fn place<'a>(&self, from: Node, path: &'a str) -> Found<Place<'a>> {
        let parts = parts(path)?;
        let (&name, before) = parts.split_last().ok_or(Errno::Invalid)?;
        let directory = self.walk(from, before)?;
        let node = self.children(directory)?.get(name).copied();
        let must_be_directory = path.ends_with('/');
        if must_be_directory && node.is_some_and(|node| self.kind(node) != Kind::Directory) {
            return Err(Errno::NotDirectory);
        }
        Ok(Place { directory, name, node, must_be_directory })
    }

    pub(crate) fn open(&mut self, from: Node, path: &str, how: u32) -> Found<Node> {
        let wants = |flag| how & flag != 0;
        let node = match self.find(from, path) {
            Ok(_) if wants(opening::EXCLUSIVE) => return Err(Errno::Exists),
            Ok(node) => node,
            Err(Errno::NotFound) if wants(opening::CREATE) => {
                if wants(opening::DIRECTORY) {
                    return Err(Errno::Invalid);
                }
                let place = self.place(from, path)?;
                if place.must_be_directory {
                    return Err(Errno::IsDirectory);
                }
                let node = self.unnamed(Vec::new().into());
                self.name(place.directory, place.name, node);
                node
            }
            Err(error) => return Err(error),
        };
        if wants(opening::DIRECTORY) && self.kind(node) != Kind::Directory {
            return Err(Errno::NotDirectory);
        }
        if wants(opening::TRUNCATE) {
            self.resize(node, 0)?;
        }
        Ok(node)
    }

    pub(crate) fn make_directory(&mut self, from: Node, path: &str) -> Found<()> {
        let place = self.place(from, path)?;
        if place.node.is_some() {
            return Err(Errno::Exists);
        }
        let node = self.add(Entry::Directory { parent: place.directory, children: BTreeMap::new() });
        self.name(place.directory, place.name, node);
        Ok(())
    }

    pub(crate) fn remove_directory(&mut self, from: Node, path: &str) -> Found<()> {
        let place = self.place(from, path)?;
        if !self.children(place.node.ok_or(Errno::NotFound)?)?.is_empty() {
            return Err(Errno::NotEmpty);
        }
        self.forget(&place);
        Ok(())
    }

    pub(crate) fn unlink(&mut self, from: Node, path: &str) -> Found<()> {
        let place = self.place(from, path)?;
        if self.kind(place.node.ok_or(Errno::NotFound)?) == Kind::Directory {
            return Err(Errno::IsDirectory);
        }
        self.forget(&place);
        Ok(())
    }

    pub(crate) fn link(&mut self, from: Node, path: &str, to: Node, new_path: &str) -> Found<()> {
        let node = self.find(from, path)?;
        if self.kind(node) == Kind::Directory {
            return Err(Errno::NotPermitted);
        }
        let place = self.place(to, new_path)?;
        if place.node.is_some() {
            return Err(Errno::Exists);
        }
        if place.must_be_directory {
            return Err(Errno::NotFound);
        }
        self.name(place.directory, place.name, node);
        Ok(())
    }

    fn is_inside(&self, mut node: Node, of: Node) -> bool {
        loop {
            match self.entries.get(node.0) {
                _ if node == of => return true,
                Some(Entry::Directory { parent, .. }) if *parent != node => node = *parent,
                _ => return false,
            }
        }
    }

    pub(crate) fn rename(&mut self, from: Node, path: &str, to: Node, new_path: &str) -> Found<()> {
        let old = self.place(from, path)?;
        let node = old.node.ok_or(Errno::NotFound)?;
        let new = self.place(to, new_path)?;
        if new.node == Some(node) {
            return Ok(());
        }
        let moves_directory = self.kind(node) == Kind::Directory;
        if moves_directory && self.is_inside(new.directory, node) {
            return Err(Errno::Invalid);
        }
        match new.node.map(|replaced| self.children(replaced)) {
            Some(Ok(_)) if !moves_directory => return Err(Errno::IsDirectory),
            Some(Ok(children)) if !children.is_empty() => return Err(Errno::NotEmpty),
            Some(Err(_)) if moves_directory => return Err(Errno::NotDirectory),
            None if new.must_be_directory && !moves_directory => return Err(Errno::NotDirectory),
            _ => {}
        }
        self.forget(&old);
        self.name(new.directory, new.name, node);
        Ok(())
    }

    pub(crate) fn list(&self, node: Node) -> Found<impl Iterator<Item = (&str, Node)>> {
        let Some(Entry::Directory { parent, children }) = self.entries.get(node.0) else {
            return Err(Errno::NotDirectory);
        };
        let inside = children.iter().map(|(name, &node)| (name.as_str(), node));
        Ok([(".", node), ("..", *parent)].into_iter().chain(inside))
    }

    fn contents(&mut self, node: Node) -> Found<&mut Vec<u8>> {
        match self.entries.get_mut(node.0) {
            Some(Entry::File(contents)) => Ok(contents.bytes_mut()),
            _ => Err(Errno::IsDirectory),
        }
    }

    pub(crate) fn size(&self, node: Node) -> u64 {
        match self.entries.get(node.0) {
            Some(Entry::File(contents)) => contents.bytes().len() as u64,
            _ => 0,
        }
    }

    pub(crate) fn resize(&mut self, node: Node, size: u64) -> Found<()> {
        let size = usize::try_from(size).ok().filter(|&size| size <= self.most_bytes).ok_or(Errno::FileTooBig)?;
        self.contents(node)?.resize(size, 0);
        Ok(())
    }

    pub(crate) fn read(&self, node: Node, at: u64, most: usize) -> Found<&[u8]> {
        let Some(Entry::File(contents)) = self.entries.get(node.0) else { return Err(Errno::IsDirectory) };
        let rest = usize::try_from(at).ok().and_then(|at| contents.bytes().get(at..)).unwrap_or_default();
        Ok(rest.get(..most).unwrap_or(rest))
    }

    pub(crate) fn room(&mut self, node: Node, at: u64, count: usize) -> Found<&mut [u8]> {
        let end = at.checked_add(count as u64).ok_or(Errno::FileTooBig)?;
        if end > self.size(node) {
            self.resize(node, end)?;
        }
        let start = usize::try_from(at).map_err(|_| Errno::FileTooBig)?;
        Ok(self.contents(node)?.get_mut(start..start + count).unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files() -> Files {
        let mut files = Files::new(100);
        files.put("input.txt", b"1 2\n".to_vec());
        files.put("output.txt", Vec::new());
        files
    }

    const ROOT: Node = Files::ROOT;

    #[test]
    fn a_path_cannot_leave_its_directory() {
        let mut files = files();
        for path in ["/input.txt", "..", "../x", "a/../../x"] {
            assert_eq!(files.find(ROOT, path), Err(Errno::NotCapable));
        }
        assert_eq!(files.find(ROOT, "a\0b"), Err(Errno::Invalid));
        files.make_directory(ROOT, "d").unwrap();
        assert_eq!(files.find(ROOT, "./d/..//input.txt"), files.find(ROOT, "input.txt"));
        assert_eq!(files.find(ROOT, "input.txt/"), Err(Errno::NotDirectory));
        assert_eq!(files.find(ROOT, "input.txt/x"), Err(Errno::NotDirectory));
    }

    #[test]
    fn opening_follows_the_flags() {
        let mut files = files();
        assert_eq!(files.open(ROOT, "new", 0), Err(Errno::NotFound));
        let new = files.open(ROOT, "new", opening::CREATE).unwrap();
        files.room(new, 2, 3).unwrap().copy_from_slice(b"abc");
        assert_eq!(files.read(new, 0, 9), Ok(b"\0\0abc".as_slice()));
        assert_eq!(files.open(ROOT, "new", opening::CREATE), Ok(new));
        assert_eq!(files.open(ROOT, "new", opening::CREATE | opening::EXCLUSIVE), Err(Errno::Exists));
        assert_eq!(files.open(ROOT, "new", opening::DIRECTORY), Err(Errno::NotDirectory));
        assert_eq!(files.open(ROOT, "missing/new", opening::CREATE), Err(Errno::NotFound));
        files.open(ROOT, "new", opening::TRUNCATE).unwrap();
        assert_eq!(files.size(new), 0);
    }

    #[test]
    fn an_open_file_outlives_its_name() {
        let mut files = files();
        let input = files.find(ROOT, "input.txt").unwrap();
        files.unlink(ROOT, "input.txt").unwrap();
        assert_eq!(files.find(ROOT, "input.txt"), Err(Errno::NotFound));
        assert_eq!(files.read(input, 2, 1), Ok(b"2".as_slice()));
        assert_eq!(files.read(input, 99, 1), Ok(b"".as_slice()));
    }

    #[test]
    fn directories_are_made_listed_moved_and_removed() {
        let mut files = files();
        files.make_directory(ROOT, "a").unwrap();
        files.make_directory(ROOT, "a/b/").unwrap();
        assert_eq!(files.make_directory(ROOT, "a"), Err(Errno::Exists));
        files.rename(ROOT, "input.txt", ROOT, "a/b/i").unwrap();
        assert_eq!(files.remove_directory(ROOT, "a"), Err(Errno::NotEmpty));
        assert_eq!(files.unlink(ROOT, "a"), Err(Errno::IsDirectory));
        assert_eq!(files.rename(ROOT, "a", ROOT, "a/b/c"), Err(Errno::Invalid));
        assert_eq!(files.rename(ROOT, "output.txt", ROOT, "a"), Err(Errno::IsDirectory));
        assert_eq!(files.rename(ROOT, "a", ROOT, "output.txt"), Err(Errno::NotDirectory));
        files.rename(ROOT, "a/b", ROOT, "c").unwrap();
        let names = |files: &Files, path| {
            let node = files.find(ROOT, path).unwrap();
            files.list(node).unwrap().map(|(name, _)| name.to_string()).collect::<Vec<_>>()
        };
        assert_eq!(names(&files, "."), [".", "..", "a", "c", "output.txt"]);
        assert_eq!(names(&files, "c"), [".", "..", "i"]);
        let c = files.find(ROOT, "c").unwrap();
        assert_eq!(files.list(c).unwrap().nth(1), Some(("..", ROOT)));
        files.remove_directory(ROOT, "a").unwrap();
        assert_eq!(files.remove_directory(ROOT, "output.txt"), Err(Errno::NotDirectory));
    }

    #[test]
    fn links_share_what_is_in_a_file() {
        let mut files = files();
        files.link(ROOT, "input.txt", ROOT, "same").unwrap();
        assert_eq!(files.find(ROOT, "same"), files.find(ROOT, "input.txt"));
        assert_eq!(files.link(ROOT, "input.txt", ROOT, "same"), Err(Errno::Exists));
        files.rename(ROOT, "same", ROOT, "input.txt").unwrap();
        assert!(files.find(ROOT, "same").is_ok());
    }

    #[test]
    fn a_file_cannot_grow_without_end() {
        let mut files = files();
        let output = files.find(ROOT, "output.txt").unwrap();
        assert!(files.room(output, 90, 10).is_ok());
        assert_eq!(files.room(output, 91, 10), Err(Errno::FileTooBig));
        assert_eq!(files.room(output, u64::MAX, 10), Err(Errno::FileTooBig));
        assert_eq!(files.resize(output, 101), Err(Errno::FileTooBig));
        assert_eq!(files.resize(ROOT, 1), Err(Errno::IsDirectory));
    }
}
