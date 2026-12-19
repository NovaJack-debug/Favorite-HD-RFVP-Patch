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
}
impl LocalNames {
    fn resolve<'a>(&'a self,p:&'a str)->&'a str {
        self.aliases.get(&p.to_ascii_lowercase()).map_or(p, String::as_str)
    }
}
impl RfvpStorage for LocalNames {
    fn list(&self,p:&str)->RfvpResult<Vec<String>> {
        let mut list=self.dir.list(p)?;
        if p.eq_ignore_ascii_case("graph_bs") {
            list.extend(self.aliases.keys().filter_map(|s|s.strip_prefix("graph_bs/").map(String::from)));
        }
        Ok(list)
    }
    fn read(&self,p:&str)->RfvpResult<Vec<u8>> { self.dir.read(self.resolve(p)) }
    fn exists(&self,p:&str)->bool { self.dir.exists(self.resolve(p)) }
    fn open(&self,p:&str)->RfvpResult<Box<dyn RfvpFile+Send>> { self.dir.open(self.resolve(p)) }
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

pub(super) fn mount(vfs:&mut Vfs, pack:&Path, root:&Path)->Result<()> {
    let list=env::var_os("FAVORITE_MEMORIA_INDEX").context("missing Memoria manifest")?;
    let cn=env::var_os("FAVORITE_HD_MEMORIA_CN").context("missing Steam CN UI source")?;
    let dir=StdDir::new(root);
    let mut aliases=HashMap::new();
    for filename in dir.list("graph_bs").map_err(|_|anyhow::anyhow!("missing graph_bs"))? {
        let (bytes,_,failed)=encoding_rs::SHIFT_JIS.encode(&filename);
        if failed { continue; }
        let alt=encoding_rs::GBK.decode(&bytes).0;
        if alt!=filename {
            let key=format!("graph_bs/{}",alt.to_ascii_lowercase());
            ensure!(aliases.insert(key,format!("graph_bs/{filename}")).is_none(),"ambiguous portrait alias");
        }
    }
    vfs.set_loose_dir(Some(Arc::new(LocalNames{dir,aliases})));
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
