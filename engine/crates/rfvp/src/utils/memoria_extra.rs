//! Optional, read-only Memoria adapter. No images are decoded while mounting.
use crate::host_api::{std_fs::{StdFile,StdDir},RfvpStorage,RfvpError,RfvpResult,RfvpFile};
use crate::subsystem::resources::vfs::{Vfs,HostPackFile};
use anyhow::{ensure,Context,Result};
use std::{collections::{HashMap,HashSet},path::Path,fs,sync::Arc,env,io::Read};

// The GBK edition uses the original byte sequences for Japanese asset names.
// Supply aliases from the installed filenames; never rename users' files.
struct LocalNames {
    dir: StdDir,
    aliases: HashMap<String,String>,
    originals: Option<(StdDir, HashSet<String>)>,
}
impl LocalNames {
    fn resolve<'a>(&'a self, p: &'a str) -> (&'a StdDir, &'a str) {
        let key = p.to_ascii_lowercase();
        let local = self.aliases.get(&key).map_or(p, String::as_str);
        if let Some((cache, keys)) = &self.originals {
            if let Some(name) = keys.get(&key).or_else(||keys.get(local)) {
                return (cache, name);
            }
        }
        (&self.dir, local)
    }
}
impl RfvpStorage for LocalNames {
    fn list(&self,p:&str)->RfvpResult<Vec<String>> {
        let mut list=self.dir.list(p).unwrap_or_default();
        if p.eq_ignore_ascii_case("graph_bs") || p.eq_ignore_ascii_case("graph") {
            let prefix = format!("{}/", p.to_ascii_lowercase());
            list.extend(self.aliases.keys().filter_map(|s|s.strip_prefix(&prefix).map(String::from)));
        }
        if let Some((_, keys)) = &self.originals {
            let prefix = format!("{}/", p.to_ascii_lowercase());
            list.extend(keys.iter().filter_map(|s|s.strip_prefix(&prefix).map(String::from)));
        }
        Ok(list)
    }
    fn read(&self,p:&str)->RfvpResult<Vec<u8>> { let (dir,path)=self.resolve(p); dir.read(path) }
    fn exists(&self,p:&str)->bool { let (dir,path)=self.resolve(p); dir.exists(path) }
    fn open(&self,p:&str)->RfvpResult<Box<dyn RfvpFile+Send>> { let (dir,path)=self.resolve(p); dir.open(path) }
    fn write(&self,_:&str,_:&[u8])->RfvpResult<()> { Err(RfvpError::Unsupported) }
    fn remove(&self,_:&str)->RfvpResult<()> { Err(RfvpError::Unsupported) }
}
// The Steam atlas has a transparent second row, and its loose graph directory
// has no preview sheets for the seven Memory Mode columns.
const ALBUM_KEYS: [&str; 8] = [
    "a_top_p1", "a_mem_cp1", "a_mem_cp2", "a_mem_cp3",
    "a_mem_cp4", "a_mem_cp5", "a_mem_cp6", "a_mem_cp7",
];

fn mount_album(vfs: &mut Vfs, pack: &Path) -> Result<()> {
    let album = pack.with_file_name("AlbumHD.bin");
    if pack.file_name() != Some(std::ffi::OsStr::new("LocalHD.bin")) || !album.try_exists()? {
        return Ok(());
    }
    let source = HostPackFile::new(StdFile(fs::File::open(album)?))
        .map_err(|_| anyhow::anyhow!("cannot open Memoria album pack"))?;
    vfs.add_pack_source("memoria_album", Arc::new(source))?;
    for name in ALBUM_KEYS {
        let path = format!("memoria_album/{name}");
        let mut h = [0; 24];
        vfs.open_stream(&path)?.read_exact(&mut h)?;
        let size = (u16::from_le_bytes([h[20], h[21]]), u16::from_le_bytes([h[22], h[23]]));
        let expected = if name == "a_top_p1" { (1920, 585) } else { (1160, 680) };
        ensure!(&h[..4] == b"hzc1" && &h[12..16] == b"NVSG" && size == expected,
                "invalid Memoria album asset {name}");
        // Alias before loose-file lookup so the existing blank menu row is replaced.
        vfs.alias_pack_entry(&format!("graph/{name}"), &path);
    }
    Ok(())
}

// The launcher passes only verified originals. Keep them lazy, below the
// explicit album aliases and above the third-party loose files and packs.
fn original_keys(names: &str) -> Result<HashSet<String>> {
    let mut keys = HashSet::new();
    for name in names.split(',') {
        let key = name.to_ascii_lowercase();
        let ui = key.strip_prefix("graph/").is_some_and(|s| {
            !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        });
        ensure!(ui || key == "graph/x禁止" || key == "graph_vis/komomo_e02c", "invalid original asset key");
        keys.insert(key);
    }
    Ok(keys)
}

pub(super) fn translated_script() -> bool {
    matches!(env::var("FAVORITE_HD_STEAM_EH").as_deref(), Ok("cn" | "bili"))
        || env::var_os("FAVORITE_HD_STEAM_PORT").is_some()
}

// Only the exact loose filenames from this edition may override the Steam base.
// Other files in the downloaded folder (notably executables) are never mounted.
const EH_BILI_FILES: &str = include_str!("eh_bili.csv");

fn bili_files(root: &Path, aliases: &mut HashMap<String,String>) -> Result<(StdDir, HashSet<String>)> {
    ensure!(root.is_absolute(), "missing absolute EH asset path");
    let dir = StdDir::new(root);
    let mut keys = HashSet::new();
    for line in EH_BILI_FILES.lines().skip(1) {
        let (path, _) = line.split_once(',').context("invalid EH manifest")?;
        keys.insert(path.to_ascii_lowercase());
    }
    // This patch spells the Japanese system graphic using its GBK alias.
    // A renamed copy is also valid. Prefer the patch over the stock graphic.
    let encoded = "graph/x嬛巭";
    let japanese = "graph/x禁止";
    if dir.exists(encoded) {
        aliases.insert(japanese.into(), encoded.into());
    } else {
        keys.remove(encoded);
        keys.insert(japanese.into());
        aliases.insert(encoded.into(), japanese.into());
    }
    Ok((dir,keys))
}

pub(super) fn mount_files(vfs: &mut Vfs, root: &Path, extra: bool) -> Result<()> {
    let dir=StdDir::new(root);
    let mut aliases=HashMap::new();
    let bili = env::var("FAVORITE_HD_STEAM_EH").as_deref() == Ok("bili");
    let portraits = if extra {
        dir.list("graph_bs").map_err(|_|anyhow::anyhow!("missing graph_bs"))?
    } else {
        Vec::new()
    };
    // A real filename wins over an inferred alias in a mixed installation.
    let present: HashSet<_> = portraits.iter().filter(|_| bili)
        .map(|name| format!("graph_bs/{}", name.to_ascii_lowercase())).collect();
    for filename in portraits {
        let (bytes,_,failed)=encoding_rs::SHIFT_JIS.encode(&filename);
        if !failed {
            let alt=encoding_rs::GBK.decode(&bytes).0;
            if alt==filename { continue; }
            let key=format!("graph_bs/{}",alt.to_ascii_lowercase());
            if !present.contains(&key) {
                ensure!(aliases.insert(key,format!("graph_bs/{filename}")).is_none(),"ambiguous portrait alias");
            }
        }
        // Some users have already renamed their portraits with a separate
        // compatibility utility. Resolve reversible aliases in either direction.
        if bili {
            let (gbk, _, failed) = encoding_rs::GBK.encode(&filename);
            if failed { continue; }
            let (jp, _, failed) = encoding_rs::SHIFT_JIS.decode(&gbk);
            if failed || jp == filename || jp.contains(['/', '\\']) { continue; }
            let key = format!("graph_bs/{}",jp.to_ascii_lowercase());
            if !present.contains(&key) {
                aliases.entry(key).or_insert_with(||format!("graph_bs/{filename}"));
            }
        }
    }
    let originals = if bili {
        let patch = env::var_os("FAVORITE_HD_EH_PATCH").map(std::path::PathBuf::from);
        Some(bili_files(patch.as_deref().unwrap_or(root), &mut aliases)?)
    } else if translated_script() {
        // Translated scripts can use both Japanese and Chinese byte sequences.
        let (bytes, _, _) = encoding_rs::SHIFT_JIS.encode("graph/x禁止");
        aliases.insert(encoding_rs::GBK.decode(&bytes).0.to_ascii_lowercase(), "graph/x禁止".into());
        None
    } else if let Ok(names) = env::var("FAVORITE_MEMORIA_KEYS") {
        let cache = env::var_os("FAVORITE_MEMORIA_BASE").context("missing Memoria cache")?;
        Some((StdDir::new(cache), original_keys(&names)?))
    } else {
        None
    };
    vfs.set_loose_dir(Some(Arc::new(LocalNames{dir,aliases,originals})));
    Ok(())
}

pub(super) fn mount(vfs:&mut Vfs, pack:&Path)->Result<()> {
    let list=env::var_os("FAVORITE_MEMORIA_INDEX").context("missing Memoria manifest")?;
    let cn=env::var_os("FAVORITE_HD_MEMORIA_CN").context("missing Steam CN UI source")?;
    let file=HostPackFile::new(StdFile(fs::File::open(pack)?))
        .map_err(|_|anyhow::anyhow!("cannot open local overlay"))?;
    vfs.add_pack_source("memoria_local",Arc::new(file))?;
    let mut seen=HashSet::new();
    let entries=fs::read_to_string(list)?;
    for name in entries.lines() {
        ensure!(name.contains("_h") && name.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_') && seen.insert(name),"invalid overlay key");
        let dest=format!("graph_vis1/{name}");
        if vfs.open_stream(&dest).is_ok() {continue}
        let source=format!("memoria_local/{name}");
        let mut h=[0;24];
        vfs.open_stream(&source)?.read_exact(&mut h)?;
        let dims=(u16::from_le_bytes([h[20],h[21]]),u16::from_le_bytes([h[22],h[23]]));
        ensure!(&h[0..4]==b"hzc1" && &h[12..16]==b"NVSG" && matches!(dims,(3840,2160)|(1600,1200)),"invalid supplemental resource");
        vfs.alias_pack_entry(&dest,&source);
    }
    ensure!(seen.len()==244,"incomplete overlay manifest");
    mount_album(vfs, pack)?;
    crate::script::parser::steam_memoria::install_extra_ui(Path::new(&cn))?;
    Ok(())
}

#[cfg(test)]
#[test]
fn bili_overlay_priority() -> Result<()> {
    let temp = env::temp_dir().join(format!("rfvp-eh-files-{}-{}", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos()));
    let game = temp.join("game");
    let patch = temp.join("EH-Bili");
    fs::create_dir_all(game.join("graph"))?;
    fs::create_dir_all(patch.join("graph"))?;
    fs::write(game.join("graph/x禁止"), b"base")?;
    fs::write(game.join("graph/other"), b"stock")?;
    fs::write(patch.join("graph/other"), b"ignore me")?;
    fs::write(patch.join("graph/x嬛巭"), b"patch")?;
    fs::write(patch.join("graph/opt_parts"), b"ui")?;
    for renamed in [false, true] {
        if renamed {
            fs::rename(patch.join("graph/x嬛巭"), patch.join("graph/x禁止"))?;
        }
        let mut aliases = HashMap::new();
        let files = bili_files(&patch, &mut aliases)?;
        assert_eq!(files.1.len(), 2191);
        let mut vfs = Vfs::default();
        vfs.set_loose_dir(Some(Arc::new(LocalNames {
            dir: StdDir::new(&game), aliases, originals: Some(files),
        })));
        assert_eq!(vfs.read_file(r"GRAPH\OPT_PARTS")?, b"ui");
        assert_eq!(vfs.read_file("graph/x禁止")?, b"patch");
        assert_eq!(vfs.read_file("graph/x嬛巭")?, b"patch");
        assert_eq!(vfs.read_file("graph/other")?, b"stock");
    }
    fs::remove_dir_all(temp)?;
    Ok(())
}

#[cfg(test)]
#[test]
fn original_asset_priority() -> Result<()> {
    let temp = env::temp_dir().join(format!("rfvp-memoria-{}-{}", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos()));
    fs::create_dir(&temp)?;
    let game = temp.join("game");
    let cache = temp.join("cache");
    fs::create_dir_all(game.join("graph"))?;
    fs::create_dir_all(cache.join("graph"))?;
    fs::create_dir_all(cache.join("graph_vis"))?;
    fs::write(game.join("graph/opt_parts"), b"third party")?;
    fs::write(game.join("graph/other"), b"untouched")?;
    fs::write(cache.join("graph/opt_parts"), b"original")?;
    fs::write(cache.join("graph/other"), b"unverified")?;
    fs::write(cache.join("graph_vis/komomo_e02c"), b"missing entry")?;
    let mut vfs = Vfs::default();
    vfs.set_loose_dir(Some(Arc::new(LocalNames {
        dir: StdDir::new(game),
        aliases: HashMap::new(),
        originals: Some((StdDir::new(cache), original_keys("graph/opt_parts,graph_vis/KOMOMO_e02c")?)),
    })));
    assert_eq!(vfs.read_file(r"GRAPH\OPT_PARTS")?, b"original");
    assert_eq!(vfs.read_file("graph/other")?, b"untouched");
    assert_eq!(vfs.read_file("graph_vis/KOMOMO_e02c")?, b"missing entry");
    fs::remove_dir_all(temp)?;
    Ok(())
}

#[cfg(test)]
#[test]
fn original_asset_filter() {
    assert_eq!(original_keys("graph/opt_parts,graph/x禁止,graph_vis/KOMOMO_e02c").unwrap().len(), 3);
    for path in ["graph/", "graph/../x", "graph/dir/x", "graph_vis/other", "voice/a", "C:/graph/x"] {
        assert!(original_keys(path).is_err());
    }
}

#[cfg(test)]
#[test]
#[ignore = "requires an isolated patched Steam directory and the verified original cache"]
fn original_cache_check() -> Result<()> {
    use crate::script::parser::Nls;
    let root = env::var("TEST_STEAM_ROOT")?;
    let cache = env::var("FAVORITE_MEMORIA_BASE")?;
    let keys = original_keys(&env::var("FAVORITE_MEMORIA_KEYS")?)?;
    assert_eq!(keys.len(), 270);
    super::set_base_path(&root);
    let vfs = super::desktop_vfs(Nls::ShiftJIS)?;
    let mut replaced = 0;
    for key in &keys {
        let bytes = vfs.read_file(&key.to_ascii_uppercase().replace('/', "\\"))?;
        ensure!(bytes == fs::read(Path::new(&cache).join(key))?, "cache mismatch {key}");
        if key.starts_with("graph/") && bytes != fs::read(Path::new(&root).join(key))? {
            replaced += 1;
        }
    }
    assert!(replaced > 0);
    eprintln!("verified {} cached resources, {replaced} changed UI files", keys.len());
    Ok(())
}

#[cfg(test)]
#[test]
#[ignore = "requires a local copy of the Steam HD build and resource manifest"]
fn extra_header_check() -> Result<()> {
    use crate::script::parser::{Nls,Parser};
    let root=Path::new(&env::var_os("TEST_STEAM_ROOT").unwrap()).to_owned();
    super::set_base_path(root.to_str().unwrap());
    let parser=Parser::from_bytes(fs::read(env::var_os("TEST_STEAM_PREPARED").unwrap())?, Nls::GBK)?;
    assert_eq!(parser.get_screen_size(), (1920,1080));
    assert!(crate::hd_rewind::detect(&parser));
    let vfs=super::desktop_vfs(Nls::GBK)?;
    if env::var_os("TEST_MEMORIA_ALBUM").is_some() {
        use crate::subsystem::resources::texture::NvsgTexture;
        for name in ALBUM_KEYS {
            let buf = vfs.read_file(&format!("GRAPH\\{}", name.to_ascii_uppercase()))?;
            assert_eq!(buf.as_slice(), vfs.read_file(&format!("memoria_album/{name}"))?.as_slice());
            let mut tex = NvsgTexture::new(name);
            tex.read_texture(&buf, |_| true)?;
            let rgba = tex.get_texture(0)?.into_rgba8();
            let region = if name == "a_top_p1" {
                assert_ne!(buf, fs::read(root.join("graph/a_top_p1"))?);
                76..148
            } else {
                0..rgba.height()
            };
            assert!(rgba.enumerate_pixels().any(|(_, y, p)| region.contains(&y) && p[3] != 0),
                    "empty album asset {name}");
        }
        for name in ["a_top_s1", "a_mem_s1", "a_mem_p2", "a_mas_p1"] {
            let path = format!("graph/{name}");
            assert_eq!(vfs.read_file(&path)?.as_slice(), fs::read(root.join(path))?.as_slice());
        }
        eprintln!("album: menu row + 7 preview sheets decoded, 4 Steam assets unchanged");
    }
    let mut counts=[0;2];
    let mut names=HashSet::new();
    for line in fs::read_to_string(env::var_os("TEST_CALLS").unwrap())?.lines().skip(1) {
        let fields: Vec<_>=line.split('\t').collect();
        let path=fields[5];
        let mut h=[0;24];
        vfs.open_stream(path)?.read_exact(&mut h)?;
        assert_eq!(&h[12..16],b"NVSG");
        let dim=(u16::from_le_bytes([h[20],h[21]]),u16::from_le_bytes([h[22],h[23]]));
        if fields[6]=="found" {assert_eq!(dim,(3840,2160));}
        else {assert!(matches!(dim,(1600,1200)|(3840,2160)));}
        names.insert(path.to_string());
        counts[usize::from(fields[6]=="found")]+=1;
    }
    assert_eq!(counts,[553,45]);
    assert_eq!(names.len(),265);
    let mut portraits=0;
    for entry in fs::read_dir(root.join("graph_bs"))? {
        let name=entry?.file_name().into_string().unwrap();
        if !name.starts_with("CHR_") {continue}
        let (bytes,_,failed)=encoding_rs::SHIFT_JIS.encode(&name);
        if failed { continue; }
        let alias=encoding_rs::GBK.decode(&bytes).0;
        let mut head=[0;24];
        vfs.open_stream(&format!("graph_bs/{alias}"))?.read_exact(&mut head)?;
        assert_eq!(&head[12..16],b"NVSG");
        portraits+=1;
    }
    eprintln!("requests={counts:?}, distinct={}, portraits={portraits}",names.len());
    assert!(portraits>=600);
    Ok(())
}
