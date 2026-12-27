#![windows_subsystem="windows"]
use eframe::egui::{self,Color32,RichText};
use std::{fs,path::{Path,PathBuf},sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}},thread};
use winreg::{RegKey,enums::*};

#[derive(Clone)] struct Game{name:String,path:String,why:String,sure:bool}
#[derive(Default)] struct State{games:Vec<Game>,now:String,folders:usize,denied:usize,log:Vec<String>}
type S=Arc<Mutex<State>>;

fn add(s:&S,scope:&Option<String>,name:&str,path:&Path,why:&str,sure:bool){
    if !path.exists(){return}
    let p=path.to_string_lossy().replace('/',"\\").trim_end_matches('\\').to_string(); let l=p.to_lowercase();
    if let Some(sc)=scope{ if !(l==*sc||l.starts_with(&format!("{sc}\\"))){return} }
    let mut st=s.lock().unwrap();
    if st.games.iter().any(|g|g.path.to_lowercase()==l){return}
    let name=if name.is_empty(){path.file_name().map(|n|n.to_string_lossy().into_owned()).unwrap_or(p.clone())}else{name.into()};
    st.games.push(Game{name,path:p,why:why.into(),sure});
}
fn quoted(line:&str)->Vec<String>{line.split('"').skip(1).step_by(2).map(|x|x.replace("\\\\","\\")).collect()}
fn value(t:&str,key:&str)->String{
    let k=format!("\"{key}\"");
    t.find(&k).and_then(|i|quoted(t[i+k.len()..].trim_start().trim_start_matches(':')).first().cloned()).unwrap_or_default()
}
fn keys(sub:&str)->Vec<RegKey>{
    let mut v=vec![];
    for h in [HKEY_LOCAL_MACHINE,HKEY_CURRENT_USER]{ for f in [KEY_WOW64_64KEY,KEY_WOW64_32KEY]{
        if let Ok(k)=RegKey::predef(h).open_subkey_with_flags(sub,KEY_READ|f){ for n in k.enum_keys().flatten(){ if let Ok(c)=k.open_subkey_with_flags(n,KEY_READ|f){v.push(c)} } }
    }}
    v
}
fn get(k:&RegKey,n:&str)->String{k.get_value(n).unwrap_or_default()}

fn launchers(s:&S,sc:&Option<String>){
    if let Ok(k)=RegKey::predef(HKEY_CURRENT_USER).open_subkey("Software\\Valve\\Steam"){
        let root=get(&k,"SteamPath"); let mut libs=vec![root.clone()];
        for line in fs::read_to_string(format!("{root}/steamapps/libraryfolders.vdf")).unwrap_or_default().lines(){
            let q=quoted(line); if q.len()>1&&q[0]=="path"{libs.push(q[1].clone())} }
        for l in libs{ for e in fs::read_dir(format!("{l}/steamapps")).into_iter().flatten().flatten(){
            if e.path().extension().map_or(false,|x|x=="acf"){
                let t=fs::read_to_string(e.path()).unwrap_or_default(); let n=value(&t,"name");
                if !n.contains("Redistributable"){add(s,sc,&n,&Path::new(&l).join("steamapps\\common").join(value(&t,"installdir")),"Steam library",true)}
            }}}
    }
    let pd=std::env::var("ProgramData").unwrap_or_default();
    for e in fs::read_dir(format!("{pd}\\Epic\\EpicGamesLauncher\\Data\\Manifests")).into_iter().flatten().flatten(){
        let t=fs::read_to_string(e.path()).unwrap_or_default();
        add(s,sc,&value(&t,"DisplayName"),Path::new(&value(&t,"InstallLocation")),"Epic library",true);
    }
    for k in keys("SOFTWARE\\GOG.com\\Games"){add(s,sc,&get(&k,"gameName"),Path::new(&get(&k,"path")),"GOG",true)}
    for k in keys("SOFTWARE\\Ubisoft\\Launcher\\Installs"){add(s,sc,"",Path::new(&get(&k,"InstallDir")),"Ubisoft",true)}
    for k in keys("System\\GameConfigStore\\Children"){ let e=get(&k,"MatchedExeFullPath"); let p=Path::new(&e);
        add(s,sc,&p.file_stem().unwrap_or_default().to_string_lossy(),p,"Windows tagged it as a game",false) }
    for k in keys("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall"){
        let p=get(&k,"Publisher").to_lowercase(); let n=get(&k,"DisplayName");
        if ["electronic arts","ubisoft","blizzard","activision","riot games","rockstar","bethesda","square enix","capcom","sega","bandai","mihoyo","cognosphere","mojang"].iter().any(|x|p.contains(x))&&!n.to_lowercase().contains("launcher"){
            add(s,sc,&n,Path::new(&get(&k,"InstallLocation")),"From a game publisher",false) }
    }
    if let Ok(a)=std::env::var("APPDATA"){add(s,sc,"Minecraft (Java)",&Path::new(&a).join(".minecraft"),"Minecraft data",true)}
    if let Ok(a)=std::env::var("LOCALAPPDATA"){add(s,sc,"Roblox",&Path::new(&a).join("Roblox\\Versions"),"Roblox install",true)}
}

fn classify(dir:&Path,files:&[String],dirs:&[String])->Option<(&'static str,bool)>{
    let has=|n:&str|files.iter().any(|f|f==n);
    let ext=|list:&[&str]|files.iter().any(|f|f.rsplit_once('.').map_or(false,|(_,e)|list.contains(&e)));
    let exe=ext(&["exe"]);
    let parent=dir.parent().and_then(|p|p.file_name()).map(|n|n.to_string_lossy().to_lowercase()).unwrap_or_default();
    if ["xboxgames","gog games","epic games","riot games","ea games","games","my games"].contains(&parent.as_str())
        || (parent=="common"&&dir.to_string_lossy().to_lowercase().contains("steamapps")) {
        let launcher=dir.file_name().map_or(false,|n|{let n=n.to_string_lossy().to_lowercase();n.contains("launcher")||n.contains("redist")||n=="riot client"});
        if !launcher{return Some(("Inside a game library folder",true))}
    }
    if has("unityplayer.dll"){return Some(("Unity game",true))}
    if dirs.iter().any(|d|d=="engine")&&dir.join("Engine\\Binaries").exists(){return Some(("Unreal game",true))}
    if exe&&(dirs.iter().any(|d|d=="renpy")||has("data.win")||files.iter().any(|f|f.starts_with("game.rgss"))||dir.join("www\\js\\rpg_core.js").exists()){return Some(("Game engine files",true))}
    if exe&&(ext(&["pck","pak","vpk","wad"])||has("love.dll")||has("fna.dll")||has("sdl2.dll")||has("d3dx9_43.dll")||has("fmod.dll")||has("fmodex.dll")||has("bink2w64.dll")||has("binkw32.dll")||has("physxloader.dll")||files.iter().any(|f|f.starts_with("steam_api")||f.starts_with("xinput"))){return Some(("Has game-style files",false))}
    if files.iter().any(|f|f.ends_with(".exe")&&["dolphin","pcsx2","rpcs3","retroarch","ppsspp","cemu","ryujinx","duckstation","mame","dosbox"].iter().any(|e|f.starts_with(e))){return Some(("Emulator",false))}
    if ext(&["nes","sfc","smc","gba","gbc","n64","z64","nds","3ds","rvz","wbfs","nsp","xci","chd"]){return Some(("ROM files",false))}
    None
}

fn walk(s:&S,dir:PathBuf,depth:u8,stop:&AtomicBool){
    if stop.load(Ordering::Relaxed)||depth>12{return}
    let rd=match fs::read_dir(&dir){Ok(r)=>r,Err(e)=>{let mut st=s.lock().unwrap();st.denied+=1;if st.log.len()<200{st.log.push(format!("{}: {e}",dir.display()))}return}};
    let(mut files,mut dirs,mut subs)=(vec![],vec![],vec![]);
    for e in rd.flatten(){
        let n=e.file_name().to_string_lossy().to_lowercase();
        match e.file_type(){
            Ok(t) if t.is_dir()=>{ if !["windows","$recycle.bin","system volume information","node_modules","winsxs"].contains(&n.as_str()){subs.push(e.path())} dirs.push(n) }
            Ok(t) if t.is_file()=>files.push(n), _=>{}
        }
    }
    {let mut st=s.lock().unwrap();st.folders+=1;st.now=dir.display().to_string();
     let l=dir.to_string_lossy().to_lowercase(); if st.games.iter().any(|g|g.sure&&g.path.to_lowercase()==l){return}}
    if let Some((why,sure))=classify(&dir,&files,&dirs){ add(s,&None,"",&dir,why,sure); if sure{return} }
    for d in subs{walk(s,d,depth+1,stop)}
}

struct App{s:S,stop:Arc<AtomicBool>,job:Option<thread::JoinHandle<()>>,target:String,filter:String}
impl App{
    fn start(&mut self){
        self.s=Default::default(); self.stop=Default::default();
        let(s,stop,t)=(self.s.clone(),self.stop.clone(),self.target.trim().to_string());
        self.job=Some(thread::spawn(move||{
            let scope=if t.is_empty(){None}else{Some(t.replace('/',"\\").trim_end_matches('\\').to_lowercase())};
            launchers(&s,&scope);
            if t.is_empty(){ for c in b'A'..=b'Z'{ let r=format!("{}:\\",c as char); if Path::new(&r).exists(){walk(&s,r.into(),0,&stop)} } }
            else{ let t=if t.ends_with(':'){format!("{t}\\")}else{t}; walk(&s,t.into(),0,&stop) }
        }));
    }
    fn report(&self)->String{
        let st=self.s.lock().unwrap(); let q=|v:&str|format!("\"{}\"",v.replace('"',"\"\""));
        let mut o="\u{feff}Type,Name,Why,Location\r\n".to_string();
        for g in &st.games{o+=&format!("{},{},{},{}\r\n",if g.sure{"Game"}else{"Maybe"},q(&g.name),q(&g.why),q(&g.path))}
        o+=&format!("\r\nFolders scanned,{}\r\nFolders unreadable,{}\r\n",st.folders,st.denied);
        for l in &st.log{o+=&format!("{}\r\n",q(l))}
        o
    }
}
const PINK:Color32=Color32::from_rgb(255,80,180); const AQUA:Color32=Color32::from_rgb(80,240,230); const SUN:Color32=Color32::from_rgb(255,214,90);
impl eframe::App for App{
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        let busy=self.job.as_ref().map_or(false,|j|!j.is_finished());
        if busy{ctx.request_repaint_after(std::time::Duration::from_millis(80))} else {ctx.request_repaint_after(std::time::Duration::from_millis(400))}
        egui::TopBottomPanel::top("top").show(ctx,|ui|{
            ui.add_space(8.0); ui.vertical_centered(|ui|ui.label(RichText::new("WHERE THE FUCK ARE MY GAMES?").size(48.0).color(PINK))); let blink=ui.input(|i|i.time)%1.0<0.6;
            ui.vertical_centered(|ui|ui.label(RichText::new(if blink{"* PRESS START *"}else{" "}).color(SUN)));
            ui.horizontal(|ui|{
                ui.label("Scan:"); ui.add(egui::TextEdit::singleline(&mut self.target).hint_text("empty = whole PC").desired_width(360.0));
                if ui.button("Pick folder or drive").clicked(){ if let Some(p)=rfd::FileDialog::new().pick_folder(){self.target=p.display().to_string()} }
                if ui.button("Whole PC").clicked(){self.target.clear()}
                if busy{ if ui.button(RichText::new("STOP").color(PINK)).clicked(){self.stop.store(true,Ordering::Relaxed)} }
                else if ui.button(RichText::new("START SCAN").color(SUN).strong()).clicked(){self.start()}
            });
            ui.horizontal(|ui|{ ui.label("Search:"); ui.text_edit_singleline(&mut self.filter);
                if ui.button("Save list").clicked(){ if let Some(p)=rfd::FileDialog::new().set_file_name("my_games.csv").save_file(){
                    if let Err(e)=fs::write(p,self.report()){self.s.lock().unwrap().now=format!("Could not save: {e}")} } }
            }); ui.add_space(6.0);
        });
        let r=ctx.screen_rect(); let paint=ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground,egui::Id::new("crt")));
        let mut y=r.top(); while y<r.bottom(){ paint.hline(r.x_range(),y,egui::Stroke::new(1.0,Color32::from_black_alpha(70))); y+=3.0; }
        let(games,folders,denied,now)={let st=self.s.lock().unwrap();(st.games.clone(),st.folders,st.denied,st.now.clone())};
        egui::TopBottomPanel::bottom("status").show(ctx,|ui|{ui.add(egui::Label::new(format!("{}  folders: {folders}  unreadable: {denied}  {now}",if busy{"SCANNING"}else if self.job.is_some(){"FINISHED"}else{"READY"})).truncate())});
        egui::CentralPanel::default().show(ctx,|ui|{
            if busy{ let n=(ui.input(|i|i.time)*12.0) as usize%30; ui.label(RichText::new(format!("LOADING [{}{}{}]"," ".repeat(n),"#####"," ".repeat(30-n))).color(PINK)); }
            let f=self.filter.to_lowercase();
            ui.columns(2,|c|for(i,(title,sure,col))in[("GAMES",true,AQUA),("MIGHT BE GAMES",false,SUN)].into_iter().enumerate(){
                let list:Vec<&Game>=games.iter().filter(|g|g.sure==sure&&g.name.to_lowercase().contains(&f)).collect();
                c[i].label(RichText::new(format!("{title} [{}]",list.len())).size(20.0).color(col));
                egui::ScrollArea::vertical().id_salt(i).auto_shrink(false).show(&mut c[i],|ui|for g in list{
                    egui::Frame::group(ui.style()).show(ui,|ui|{ ui.set_width(ui.available_width());
                        ui.label(RichText::new(&g.name).color(col).strong()); ui.label(&g.why); ui.add(egui::Label::new(RichText::new(&g.path).weak()).truncate());
                        if ui.small_button("Open folder").clicked(){ let p=Path::new(&g.path); let d=if p.is_file(){p.parent().unwrap_or(p)}else{p}; let _=std::process::Command::new("explorer").arg(d).spawn(); }
                    });
                });
            });
        });
    }
}
fn main()->eframe::Result<()>{
    std::panic::set_hook(Box::new(|p|{let _=fs::write(std::env::temp_dir().join("wtfamg_error.txt"),p.to_string());}));
    let o=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1000.0,680.0]),..Default::default()};
    let r=eframe::run_native("WhereTheFuckAreMyGames",o,Box::new(|cc|{
        let mut fonts=egui::FontDefinitions::default();
        fonts.font_data.insert("vt".into(),egui::FontData::from_static(include_bytes!("vt323.ttf")));
        for f in fonts.families.values_mut(){f.insert(0,"vt".into())}
        cc.egui_ctx.set_fonts(fonts);
        let mut v=egui::Visuals::dark(); v.panel_fill=Color32::from_rgb(20,8,40); v.extreme_bg_color=Color32::BLACK;
        v.widgets.noninteractive.fg_stroke.color=Color32::from_rgb(225,215,255);
        v.widgets.noninteractive.bg_stroke=egui::Stroke::new(2.0,PINK);
        for (w,fill,line) in [(&mut v.widgets.inactive,Color32::from_rgb(60,24,100),AQUA),(&mut v.widgets.hovered,Color32::from_rgb(140,30,110),SUN),(&mut v.widgets.active,PINK,SUN)]{
            w.weak_bg_fill=fill; w.bg_fill=fill; w.bg_stroke=egui::Stroke::new(2.0,line); w.fg_stroke.color=Color32::WHITE; w.rounding=egui::Rounding::ZERO; }
        v.widgets.noninteractive.rounding=egui::Rounding::ZERO;
        cc.egui_ctx.set_visuals(v);
        cc.egui_ctx.style_mut(|s|{ for f in s.text_styles.values_mut(){f.family=egui::FontFamily::Monospace; f.size*=1.45} s.spacing.button_padding=egui::vec2(12.0,6.0); });
        Ok(Box::new(App{s:Default::default(),stop:Default::default(),job:None,target:String::new(),filter:String::new()}))
    }));
    if let Err(e)=&r{let _=fs::write(std::env::temp_dir().join("wtfamg_error.txt"),e.to_string());}
    r
}
