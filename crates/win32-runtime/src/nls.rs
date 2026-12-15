//! ICU/CLDR collation for the MSVC _Strcoll/_Strxfrm ABI.
//! This is a native Linux backend, not exact Windows NLS parity. ICU is loaded
//! dynamically; missing ICU, invalid input, locale errors, and unsupported
//! code pages fail explicitly instead of falling back to byte ordering.
use std::ffi::{c_char,c_int,c_void,CString};
use std::sync::OnceLock;
type Collator=c_void;
type Open=unsafe extern "C" fn(*const c_char,*mut i32)->*mut Collator;
type Close=unsafe extern "C" fn(*mut Collator);
type Compare=unsafe extern "C" fn(*const Collator,*const c_char,i32,*const c_char,i32,*mut i32)->i32;
type SortKey=unsafe extern "C" fn(*const Collator,*const u16,i32,*mut u8,i32)->i32;
#[link(name = "dl")]
extern "C" { fn dlopen(name:*const c_char,flags:c_int)->*mut c_void; fn dlsym(handle:*mut c_void,name:*const c_char)->*mut c_void; fn dlclose(handle:*mut c_void)->c_int; }
#[derive(Clone,Copy)]
struct Api{open:Open,close:Close,compare:Compare,sort:SortKey}
unsafe impl Send for Api{}
unsafe impl Sync for Api{}
fn sym(h:*mut c_void,base:&str,v:Option<u32>)->*mut c_void{
 let n=match v{Some(x)=>format!("{base}_{x}"),None=>base.to_owned()};
 let Ok(n)=CString::new(n)else{return std::ptr::null_mut()};
 unsafe{dlsym(h,n.as_ptr())}
}
fn load()->Option<Api>{
 let mut libs=vec!["libicui18n.so".to_owned()];
 libs.extend((60..=99).rev().map(|v|format!("libicui18n.so.{v}")));
 for lib in libs{
  let n=CString::new(lib).ok()?;
  let h=unsafe{dlopen(n.as_ptr(),2)};
  if h.is_null(){continue}
  for v in std::iter::once(None).chain((60..=99).rev().map(Some)){
   let(o,c,cmp,key)=(sym(h,"ucol_open",v),sym(h,"ucol_close",v),sym(h,"ucol_strcollUTF8",v),sym(h,"ucol_getSortKey",v));
   if !o.is_null()&&!c.is_null()&&!cmp.is_null()&&!key.is_null(){
    return Some(unsafe{Api{open:std::mem::transmute(o),close:std::mem::transmute(c),compare:std::mem::transmute(cmp),sort:std::mem::transmute(key)}});
   }
  }
  unsafe{dlclose(h);}
 }
 None
}
fn api()->Option<&'static Api>{static API:OnceLock<Option<Api>>=OnceLock::new();API.get_or_init(load).as_ref()}
pub fn backend_available()->bool{api().is_some()}
fn locale_id(p:*const u16)->Option<String>{
 if p.is_null(){return None} let mut u=Vec::new();
 for i in 0..4096{let x=unsafe{*p.add(i)};if x==0{break}u.push(x);if i==4095{return None}}
 let s=String::from_utf16(&u).ok()?;let s=s.trim();if s.is_empty(){return None}
 Some(s.split_once('.').map_or(s,|(base,_)|base).replace('-','_'))
}
fn decode(page:u32,b:&[u8])->Option<String>{
 match page{
  65001=>std::str::from_utf8(b).ok().map(str::to_owned),
  1252=>{
   const MAP:[u16;32]=[0x20AC,0x0081,0x201A,0x0192,0x201E,0x2026,0x2020,0x2021,0x02C6,0x2030,0x0160,0x2039,0x0152,0x008D,0x017D,0x008F,0x0090,0x2018,0x2019,0x201C,0x201D,0x2022,0x2013,0x2014,0x02DC,0x2122,0x0161,0x203A,0x0153,0x009D,0x017E,0x0178];
   let mut s=String::with_capacity(b.len());for &x in b{let cp=if(0x80..=0x9F).contains(&x){u32::from(MAP[(x-0x80)as usize])}else{u32::from(x)};s.push(char::from_u32(cp)?)}Some(s)
  }
  _=>None
 }
}
fn open(a:&Api,loc:&str)->Option<*mut Collator>{
 let loc=CString::new(loc).ok()?;let mut status=0;let c=unsafe{(a.open)(loc.as_ptr(),&mut status)};
 if c.is_null()||status>0{if !c.is_null(){unsafe{(a.close)(c)}}None}else{Some(c)}
}
pub fn compare(page:u32,name:*const u16,left:&[u8],right:&[u8])->Option<i32>{
 if left.contains(&0)||right.contains(&0){return None}
 let loc=locale_id(name)?;let l=CString::new(decode(page,left)?).ok()?;let r=CString::new(decode(page,right)?).ok()?;
 let ll=i32::try_from(l.as_bytes().len()).ok()?;let rl=i32::try_from(r.as_bytes().len()).ok()?;let a=api()?;let c=open(a,&loc)?;let mut status=0;
 let result=unsafe{(a.compare)(c,l.as_ptr(),ll,r.as_ptr(),rl,&mut status)};unsafe{(a.close)(c)};
 if status>0{None}else{Some(result)}
}
pub fn sort_key(page:u32,name:*const u16,source:&[u8])->Option<Vec<u8>>{
 if source.contains(&0){return None}let loc=locale_id(name)?;let s=decode(page,source)?;let u:Vec<u16>=s.encode_utf16().collect();let len=i32::try_from(u.len()).ok()?;
 let a=api()?;let c=open(a,&loc)?;let needed=unsafe{(a.sort)(c,u.as_ptr(),len,std::ptr::null_mut(),0)};
 if needed<=0{unsafe{(a.close)(c)};return None}
 let mut key=vec![0;needed as usize];let written=unsafe{(a.sort)(c,u.as_ptr(),len,key.as_mut_ptr(),needed)};unsafe{(a.close)(c)};
 if written<=0||written as usize>key.len()||key[written as usize-1]!=0{return None}
 key.truncate(written as usize-1);Some(key)
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn code_pages_decode_strictly(){
  assert_eq!(decode(65001,"ação".as_bytes()).as_deref(),Some("ação"));
  assert_eq!(decode(65001,&[0xFF]),None);
  assert_eq!(decode(1252,&[0xE9]).as_deref(),Some("é"));
  assert_eq!(decode(932,b"abc"),None);
 }
 #[test]fn locale_names_normalize(){
  let n:Vec<u16>="pt-BR.1252\0".encode_utf16().collect();
  assert_eq!(locale_id(n.as_ptr()).as_deref(),Some("pt_BR"));
 }
 #[test]fn named_locale_uses_icu_or_fails_explicitly(){
  let n:Vec<u16>="en-US\0".encode_utf16().collect();let r=compare(65001,n.as_ptr(),b"alpha",b"beta");
  if backend_available(){assert!(matches!(r,Some(x)if x<0));let k=sort_key(65001,n.as_ptr(),b"alpha").expect("sort key");assert!(!k.is_empty()&&!k.contains(&0));}
  else{assert_eq!(r,None);assert_eq!(sort_key(65001,n.as_ptr(),b"alpha"),None);}
 }
}
