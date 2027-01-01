// Read and preserve exact Win32 registry types and bytes for only the
// current isolated runner cursor scheme. No user-local computer.
using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Collections.Generic;
using System.Security.Cryptography;
using System.Text;
using Microsoft.Win32;
public static class V120ThemeRegistry {
 const string Root=@"Control Panel\Cursors";
 static readonly HashSet<string> PathNames=new HashSet<string>(new[]{"Arrow","Help","AppStarting","Wait","Crosshair","IBeam","NWPen","No","SizeNS","SizeWE","SizeNWSE","SizeNESW","SizeAll","UpArrow","Hand","Pin","Person"},StringComparer.OrdinalIgnoreCase);
 [DllImport("advapi32.dll",CharSet=CharSet.Unicode)] static extern int RegQueryValueExW(IntPtr h,string name,IntPtr reserved,out uint type,byte[] data,ref uint length);
 [DllImport("advapi32.dll",CharSet=CharSet.Unicode)] static extern int RegSetValueExW(IntPtr h,string name,uint reserved,uint type,byte[] data,uint length);
 [DllImport("advapi32.dll",CharSet=CharSet.Unicode)] static extern int RegDeleteValueW(IntPtr h,string name);
 public sealed class Raw {
   public string Subkey,Name,Base64,PathText,ExpandedPath,FileSha256,PathStatus;
   public uint Type;public bool Present;public long FileBytes;
 }
 static string Sha(byte[] bytes){using(var x=SHA256.Create())return BitConverter.ToString(x.ComputeHash(bytes)).Replace("-","").ToLowerInvariant();}
 static Raw Read(RegistryKey key,string subkey,string name,bool path){
   var r=new Raw{Subkey=subkey,Name=name,Present=false};
   uint len=0,type;int st=RegQueryValueExW(key.Handle.DangerousGetHandle(),name,IntPtr.Zero,out type,null,ref len);
   if(st==2)return r;
   if((st!=0&&st!=234)||len>1024*1024)throw new InvalidOperationException("RegQueryValueEx first "+st+" "+name+" bytes "+len);
   var b=new byte[len];uint got=len;
   st=RegQueryValueExW(key.Handle.DangerousGetHandle(),name,IntPtr.Zero,out type,b,ref got);
   if(st!=0||got!=len)throw new InvalidOperationException("Registry value changed during read "+name+" "+st);
   r.Present=true;r.Type=type;r.Base64=Convert.ToBase64String(b);
   if(path&&PathNames.Contains(name)&&(type==1||type==2)&&b.Length%2==0){
     r.PathText=Encoding.Unicode.GetString(b).TrimEnd('\0');
     r.ExpandedPath=type==2?Environment.ExpandEnvironmentVariables(r.PathText):r.PathText;
     // Only local absolute cursor paths are read, never UNC or arbitrary
     // registry strings outside the current cursor roles.
     var p=r.ExpandedPath;
     if(String.IsNullOrEmpty(p)){r.PathStatus="builtin_or_empty";return r;}
     if(p.Length<3||p[1]!=':'||(p[2]!='\\'&&p[2]!='/')){r.PathStatus="nonlocal_or_relative_unread";return r;}
     if(!p.EndsWith(".cur",StringComparison.OrdinalIgnoreCase)&&!p.EndsWith(".ani",StringComparison.OrdinalIgnoreCase)){r.PathStatus="not_cursor_file_unread";return r;}
     if(!File.Exists(p)){r.PathStatus="missing_or_inaccessible";return r;}
     using(var f=File.Open(p,FileMode.Open,FileAccess.Read,FileShare.ReadWrite|FileShare.Delete))using(var sha=SHA256.Create()){
       r.FileBytes=f.Length;r.FileSha256=BitConverter.ToString(sha.ComputeHash(f)).Replace("-","").ToLowerInvariant();r.PathStatus="local_file_hashed";
     }
   }
   return r;
 }
 static void Walk(RegistryKey key,string subkey,List<Raw> all,int depth){
   if(depth>6||all.Count>2048)throw new InvalidOperationException("unexpected cursor registry inventory");
   string[] names=key.GetValueNames();Array.Sort(names,StringComparer.OrdinalIgnoreCase);
   foreach(string n in names)all.Add(Read(key,subkey,n,subkey==""));
   string[] children=key.GetSubKeyNames();Array.Sort(children,StringComparer.OrdinalIgnoreCase);
   foreach(string n in children)using(var sub=key.OpenSubKey(n,false)){
     if(sub==null)throw new InvalidOperationException("cursor registry subkey disappeared "+n);
     Walk(sub,subkey==""?n:subkey+"\\"+n,all,depth+1);
   }
 }
 public static Raw[] Snapshot(){
   using(var key=Registry.CurrentUser.OpenSubKey(Root,false)){
     if(key==null)throw new InvalidOperationException("cursor scheme key unavailable");
     var all=new List<Raw>();Walk(key,"",all,0);return all.ToArray();
   }
 }
 public static string Signature(Raw[] rows){
   using(var ms=new MemoryStream())using(var w=new BinaryWriter(ms)){
     foreach(var r in rows){w.Write(r.Subkey??"");w.Write(r.Name??"");w.Write(r.Present);w.Write(r.Type);w.Write(r.Base64??"");w.Write(r.ExpandedPath??"");w.Write(r.PathStatus??"");w.Write(r.FileBytes);w.Write(r.FileSha256??"");}
     w.Flush();return Sha(ms.ToArray());
   }
 }
 public static Raw ReadValue(string name){using(var key=Registry.CurrentUser.OpenSubKey(Root,false)){if(key==null)throw new InvalidOperationException("cursor scheme key unavailable");return Read(key,"",name,true);}}
 static void Change(string name,Raw raw){
   if(!PathNames.Contains(name))throw new InvalidOperationException("fixture may alter only known current cursor paths");
   using(var key=Registry.CurrentUser.OpenSubKey(Root,true)){
     if(key==null)throw new InvalidOperationException("cursor scheme key write unavailable");
     int st;
     if(raw.Present){var bytes=Convert.FromBase64String(raw.Base64);st=RegSetValueExW(key.Handle.DangerousGetHandle(),name,0,raw.Type,bytes,(uint)bytes.Length);}
     else{st=RegDeleteValueW(key.Handle.DangerousGetHandle(),name);if(st==2)st=0;}
     if(st!=0)throw new InvalidOperationException("exact cursor registry fixture write "+name+" "+st);
   }
   var after=ReadValue(name);
   if(after.Present!=raw.Present||(raw.Present&&(after.Type!=raw.Type||after.Base64!=raw.Base64)))throw new InvalidOperationException("raw registry fixture verification "+name);
 }
 public static void SetFixture(string name,string absolutePath){
   if(!Path.IsPathRooted(absolutePath)||!File.Exists(absolutePath)||!absolutePath.EndsWith(".cur",StringComparison.OrdinalIgnoreCase))throw new InvalidOperationException("invalid owned fixture CUR path");
   Change(name,new Raw{Present=true,Type=1,Base64=Convert.ToBase64String(Encoding.Unicode.GetBytes(absolutePath+"\0"))});
 }
 public static void RestoreFixture(Raw original){if(original.Subkey!="")throw new InvalidOperationException("only own root fixture value restoration");Change(original.Name,original);}
}
