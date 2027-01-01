// Independent test harness; only disposable hosted Windows runners.
// No unowned window changes and no use of the user's real computer.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;

public static class V120ThemeControl {
  const string ClassName="CatCursorRust.Native.v1";
  const uint WM_SETTINGS=0x8008, WM_CLOSE=0x10, WM_DISPLAYCHANGE=0x7e, WM_TRAY=0x8001;
  [StructLayout(LayoutKind.Sequential)] struct ICONINFO { public int icon; public uint hx,hy; public IntPtr mask,color; }
  [StructLayout(LayoutKind.Sequential)] struct BITMAP {public int type,width,height,widthBytes;public ushort planes,bitsPixel;public IntPtr bits;}
  delegate bool EnumProc(IntPtr w,IntPtr state);
  [DllImport("user32")] static extern IntPtr LoadCursorW(IntPtr module,IntPtr id);
  [DllImport("user32",SetLastError=true)] static extern bool GetIconInfo(IntPtr h,out ICONINFO i);
  [DllImport("gdi32",EntryPoint="GetObjectW")] static extern int GetObject(IntPtr h,int n,out BITMAP b);
  [DllImport("gdi32")] static extern int GetBitmapBits(IntPtr h,int n,[Out]byte[] b);
  [DllImport("gdi32",SetLastError=true)] static extern bool DeleteObject(IntPtr h);
  [StructLayout(LayoutKind.Sequential)] struct DibHeader {public uint size;public int width,height;public ushort planes,bpp;public uint compression,imageSize;public int xppm,yppm;public uint used,important;}
  [StructLayout(LayoutKind.Sequential)] struct DibInfo {public DibHeader header;public uint color;}
  [DllImport("gdi32",SetLastError=true)] static extern IntPtr CreateCompatibleDC(IntPtr source);
  [DllImport("gdi32",SetLastError=true)] static extern IntPtr CreateDIBSection(IntPtr dc,ref DibInfo info,uint usage,out IntPtr bits,IntPtr section,uint offset);
  [DllImport("gdi32",SetLastError=true)] static extern IntPtr SelectObject(IntPtr dc,IntPtr obj);
  [DllImport("gdi32",SetLastError=true)] static extern bool DeleteDC(IntPtr dc);
  [DllImport("gdi32",SetLastError=true)] static extern bool GdiFlush();
  [DllImport("user32",SetLastError=true)] static extern bool DrawIconEx(IntPtr dc,int x,int y,IntPtr c,int width,int height,uint frame,IntPtr brush,uint flags);
  [DllImport("user32")] static extern bool IsWindowEnabled(IntPtr h);
  [DllImport("user32")] static extern int GetDlgCtrlID(IntPtr h);
  [DllImport("user32",SetLastError=true)] static extern uint GetGuiResources(IntPtr p,uint flags);
  [DllImport("kernel32")] static extern void SetLastError(uint code);
  [DllImport("user32")] static extern bool SystemParametersInfoW(uint a,uint b,IntPtr c,uint d);
  [DllImport("user32")] static extern bool EnumWindows(EnumProc proc,IntPtr arg);
  [DllImport("user32")] static extern bool EnumChildWindows(IntPtr w,EnumProc proc,IntPtr arg);
  [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr w,out uint pid);
  [DllImport("user32",CharSet=CharSet.Unicode)] static extern int GetClassNameW(IntPtr w,StringBuilder b,int cap);
  [DllImport("user32",CharSet=CharSet.Unicode)] static extern int GetWindowTextW(IntPtr w,StringBuilder b,int cap);
  [DllImport("user32",EntryPoint="GetWindowLongPtrW")] static extern IntPtr GetWindowLongPtr(IntPtr w,int n);
  [DllImport("user32")] static extern bool IsWindowVisible(IntPtr w);
  [DllImport("user32")] static extern IntPtr SendMessageTimeoutW(IntPtr w,uint msg,UIntPtr wp,IntPtr lp,uint flags,uint timeout,out UIntPtr value);
  [DllImport("user32")] static extern bool PostMessageW(IntPtr w,uint msg,UIntPtr wp,IntPtr lp);
  [DllImport("user32")] static extern IntPtr GetDlgItem(IntPtr w,int id);
  [DllImport("kernel32",CharSet=CharSet.Unicode,SetLastError=true)] static extern bool QueryFullProcessImageNameW(IntPtr p,uint flags,StringBuilder b,ref uint size);
  [DllImport("kernel32",CharSet=CharSet.Unicode)] static extern IntPtr GetModuleHandleW(string name);
  [DllImport("user32")] static extern int GetSystemMetrics(int n);
  [DllImport("user32",CharSet=CharSet.Unicode,SetLastError=true)] static extern IntPtr CreateWindowExW(uint ex,string cls,string title,uint style,int x,int y,int w,int h,IntPtr parent,IntPtr menu,IntPtr module,IntPtr param);
  [DllImport("user32")] static extern bool ShowWindow(IntPtr w,int cmd);
  [DllImport("user32")] static extern bool SetForegroundWindow(IntPtr w);
  [DllImport("user32")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32")] static extern bool DestroyWindow(IntPtr w);
  [DllImport("user32")] static extern IntPtr GetAncestor(IntPtr w,uint flag);
  [DllImport("user32")] static extern bool UpdateWindow(IntPtr w);
  public sealed class CursorProof {
    public int Id, Width, Height; public uint HotX,HotY;
    public bool Available; public string Signature, BitmapSignature, Error; public string[] ExplicitFrameHashes; public int DistinctFrames;
  }
  static void Need(bool yes,string msg){if(!yes)throw new InvalidOperationException(msg);}
  static string Class(IntPtr hwnd){var b=new StringBuilder(256);GetClassNameW(hwnd,b,b.Capacity);return b.ToString();}
  static string Text(IntPtr hwnd){var b=new StringBuilder(4096);GetWindowTextW(hwnd,b,b.Capacity);return b.ToString();}
  static BITMAP Bits(BinaryWriter w,IntPtr h){
    if(h==IntPtr.Zero){w.Write(0);return new BITMAP();}
    BITMAP b;Need(GetObject(h,Marshal.SizeOf(typeof(BITMAP)),out b)>0,"cursor bitmap query");
    int n=checked(Math.Abs(b.height)*b.widthBytes);
    Need(n>0&&n<=16*1024*1024,"cursor bitmap size");
    var raw=new byte[n];Need(GetBitmapBits(h,n,raw)==n,"cursor bitmap read");
    w.Write(n);w.Write(b.width);w.Write(b.height);w.Write(b.widthBytes);w.Write(b.planes);w.Write(b.bitsPixel);w.Write(raw);return b;
  }
  static string[] RenderActualSystemObject(IntPtr h,int w,int hh,int steps){
    Need(w>0&&hh>0&&w<=512&&hh<=512,"native cursor dimensions out of bound");
    IntPtr dc=IntPtr.Zero,bm=IntPtr.Zero,old=IntPtr.Zero,bits=IntPtr.Zero;var list=new List<string>();
    try{
      dc=CreateCompatibleDC(IntPtr.Zero);Need(dc!=IntPtr.Zero,"cursor capture DC");
      var info=new DibInfo{header=new DibHeader{size=(uint)Marshal.SizeOf(typeof(DibHeader)),width=w,height=-hh,planes=1,bpp=32}};
      bm=CreateDIBSection(IntPtr.Zero,ref info,0,out bits,IntPtr.Zero,0);Need(bm!=IntPtr.Zero&&bits!=IntPtr.Zero,"cursor capture DIB");
      old=SelectObject(dc,bm);Need(old!=IntPtr.Zero&&old.ToInt64()!=-1,"cursor capture selection");
      int n=checked(w*hh);var bg=new int[n];var bytes=new byte[n*4];var rgb=new byte[n*3];
      for(uint frame=0;frame<(uint)steps;frame++)using(var ms=new MemoryStream()){
       bool complete=true;
       foreach(int color in new[]{unchecked((int)0xfff5f6f8),unchecked((int)0xff1c1f26)}){
         for(int i=0;i<n;i++)bg[i]=color;Marshal.Copy(bg,0,bits,n);
         if(!DrawIconEx(dc,0,0,h,w,hh,frame,IntPtr.Zero,3)){if(frame==0)throw new InvalidOperationException("actual system cursor initial DrawIconEx failed");complete=false;break;}
         Need(GdiFlush(),"cursor GDI flush");
         Marshal.Copy(bits,bytes,0,bytes.Length);
         for(int i=0;i<n;i++){rgb[i*3]=bytes[i*4];rgb[i*3+1]=bytes[i*4+1];rgb[i*3+2]=bytes[i*4+2];}ms.Write(rgb,0,rgb.Length);
       }
       if(!complete)break; // registered stock/custom ANI may have fewer steps; final themed role must prove all eight.
       using(var sha=SHA256.Create())list.Add(BitConverter.ToString(sha.ComputeHash(ms.ToArray())).Replace("-","").ToLowerInvariant());
      }
    }finally{
      bool restore=old==IntPtr.Zero||old.ToInt64()==-1||SelectObject(dc,old)==bm;
      bool bitmap=bm==IntPtr.Zero||DeleteObject(bm);bool context=dc==IntPtr.Zero||DeleteDC(dc);
      Need(restore&&bitmap&&context,"actual system cursor probe GDI cleanup");
    }
    return list.ToArray();
  }
  public static CursorProof Snapshot(int id){
    var r=new CursorProof{Id=id};
    IntPtr h=LoadCursorW(IntPtr.Zero,new IntPtr(id));if(h==IntPtr.Zero){r.Error="LoadCursorW unavailable";return r;}
    ICONINFO a;if(!GetIconInfo(h,out a)){r.Error="GetIconInfo failed";return r;}
    try{
      using(var ms=new MemoryStream())using(var w=new BinaryWriter(ms)){
        w.Write(a.hx);w.Write(a.hy);var mask=Bits(w,a.mask);var color=Bits(w,a.color);w.Flush();
        r.Width=a.color==IntPtr.Zero?mask.width:color.width;r.Height=a.color==IntPtr.Zero?Math.Abs(mask.height)/2:Math.Abs(color.height);
        r.HotX=a.hx;r.HotY=a.hy;using(var sha=SHA256.Create())r.BitmapSignature=BitConverter.ToString(sha.ComputeHash(ms.ToArray())).Replace("-","").ToLowerInvariant();
        r.ExplicitFrameHashes=RenderActualSystemObject(h,r.Width,r.Height,(id==32514||id==32650)?8:1);r.DistinctFrames=new HashSet<string>(r.ExplicitFrameHashes).Count;
        using(var sha=SHA256.Create()){var text=r.Width+","+r.Height+","+r.HotX+","+r.HotY+";"+String.Join(";",r.ExplicitFrameHashes);r.Signature=BitConverter.ToString(sha.ComputeHash(Encoding.ASCII.GetBytes(text))).Replace("-","").ToLowerInvariant();}
        r.Available=true;return r;
      }
    }finally{bool maskOk=a.mask==IntPtr.Zero||DeleteObject(a.mask);bool colorOk=a.color==IntPtr.Zero||DeleteObject(a.color);Need(maskOk&&colorOk,"GetIconInfo-owned bitmap cleanup failed");}
  }
  public static bool ReloadScheme(){return SystemParametersInfoW(0x57,0,IntPtr.Zero,0);}
  public static string Image(Process p){
    var b=new StringBuilder(32768);uint n=(uint)b.Capacity;Need(QueryFullProcessImageNameW(p.Handle,0,b,ref n),"query owned exe image");return b.ToString();
  }
  public static void Verify(Process p,string expected){
    Need(!p.HasExited && String.Equals(Path.GetFullPath(Image(p)),Path.GetFullPath(expected),StringComparison.OrdinalIgnoreCase),"unexpected or exited child");
  }
  public static IntPtr Control(Process p,string expected){
    Verify(p,expected);IntPtr result=IntPtr.Zero;int count=0;
    EnumWindows(delegate(IntPtr w,IntPtr state){uint pid;GetWindowThreadProcessId(w,out pid);
      if(pid==(uint)p.Id&&Class(w)==ClassName&&(GetWindowLongPtr(w,-20).ToInt64()&0x80000)==0){result=w;count++;}return true;
    },IntPtr.Zero);
    return count==1?result:IntPtr.Zero;
  }
  public static bool Event(Process p,string expected,uint w,int l){
    var h=Control(p,expected);if(h==IntPtr.Zero)return false;UIntPtr result;
    return SendMessageTimeoutW(h,WM_SETTINGS,new UIntPtr(w),new IntPtr(l),3,5000,out result)!=IntPtr.Zero;
  }
  public static bool DisplayEvent(Process p,string expected){
    var h=Control(p,expected);if(h==IntPtr.Zero)return false;UIntPtr result;
    return SendMessageTimeoutW(h,WM_DISPLAYCHANGE,UIntPtr.Zero,IntPtr.Zero,3,5000,out result)!=IntPtr.Zero;
  }
  public static bool Close(Process p,string expected){
    if(p.HasExited)return true;var h=Control(p,expected);
    return h!=IntPtr.Zero&&PostMessageW(h,WM_CLOSE,UIntPtr.Zero,IntPtr.Zero)&&p.WaitForExit(15000);
  }
  public static string[] DismissKnownThemeInfo(Process p,string expected){
    if(p.HasExited)return new string[0];Verify(p,expected);var ret=new List<string>();
    EnumWindows(delegate(IntPtr w,IntPtr state){uint pid;GetWindowThreadProcessId(w,out pid);
      if(pid!=(uint)p.Id||!IsWindowVisible(w)||Class(w)!="#32770")return true;
      string title=Text(w);
      if(title!="Cat theme"&&title!="猫系指针")return true;
      var body=new List<string>();EnumChildWindows(w,delegate(IntPtr c,IntPtr q){if(Class(c).ToLowerInvariant()=="static")body.Add(Text(c));return true;},IntPtr.Zero);
      string text=String.Join("\n",body);
      if(!(text.Contains("Windows pointers retained: ")||text.Contains("Static cat pointers used: ")||text.Contains("以下角色继续使用 Windows 指针：")||text.Contains("以下角色使用静态猫系指针：")))return true;
      IntPtr ok=GetDlgItem(w,1);if(ok==IntPtr.Zero)return true;
      UIntPtr result;if(SendMessageTimeoutW(ok,0xf5,UIntPtr.Zero,IntPtr.Zero,3,5000,out result)==IntPtr.Zero)return true;
      ret.Add(title+": "+text);return true;
    },IntPtr.Zero);
    return ret.ToArray();
  }
  static uint GuiCount(Process p,uint type){SetLastError(0);uint n=GetGuiResources(p.Handle,type);int e=Marshal.GetLastWin32Error();Need(n!=0||e==0,"GetGuiResources failed "+e);return n;}
  public static uint[] Gui(Process p,string expected){Verify(p,expected);return new uint[]{GuiCount(p,0),GuiCount(p,1)};}
  // These messages enter the real App event queue. A visible production
  // modal must be separately inspected/answered, never blindly dismissed.
  public static bool OpenTrayMenu(Process p,string expected){
    var h=Control(p,expected);return h!=IntPtr.Zero&&PostMessageW(h,WM_TRAY,new UIntPtr(1),new IntPtr(0x205));
  }
  public static bool CancelOwnedTrayMenu(Process p,string expected){var h=Control(p,expected);return h!=IntPtr.Zero&&PostMessageW(h,0x001f,UIntPtr.Zero,IntPtr.Zero);}
  public static bool PostEvent(Process p,string expected,uint w,int l){
    var h=Control(p,expected);return h!=IntPtr.Zero&&PostMessageW(h,WM_SETTINGS,new UIntPtr(w),new IntPtr(l));
  }
  public sealed class ModalButton {
    public long Hwnd;public int Id;public string Text;public bool Visible,Enabled;public long Style;
  }
  public sealed class ModalProof {
    public long Hwnd;public string Title,Body;public bool HasOk,HasCancel,HasYes,HasNo;public int DefaultButton;
    public ModalButton[] Buttons;
  }
  static string ButtonText(string t){return (t??"").Replace("&","").Trim();}
  static bool Semantic(ModalButton b,int id){
    if(!b.Visible||!b.Enabled)return false;
    string t=ButtonText(b.Text);
    if(id==1)return t.Equals("OK",StringComparison.OrdinalIgnoreCase)||t=="确定"||t=="確認";
    if(id==2)return t.Equals("Cancel",StringComparison.OrdinalIgnoreCase)||t=="取消";
    if(id==6)return t.Equals("Yes",StringComparison.OrdinalIgnoreCase)||t=="是";
    if(id==7)return t.Equals("No",StringComparison.OrdinalIgnoreCase)||t=="否";
    return false;
  }
  static ModalButton FindModalButton(ModalProof m,int id){
    var exact=new List<ModalButton>();var visible=new List<ModalButton>();
    foreach(var b in m.Buttons){if(b.Visible&&b.Enabled){visible.Add(b);if(b.Id==id&&Semantic(b,id))exact.Add(b);}}
    if(exact.Count==1)return exact[0];
    // Standard unowned production error MessageBox: one actual visible
    // native Button with unambiguous OK label; do not infer it from
    // static/hidden controls or arbitrary numeric IDs.
    if(id==1&&m.Title=="ChasePaw"&&visible.Count==1&&Semantic(visible[0],1))return visible[0];
    return null;
  }
  public static ModalProof[] Modals(Process p,string expected){
    Verify(p,expected);var list=new List<ModalProof>();
    EnumWindows(delegate(IntPtr w,IntPtr state){
      uint pid;GetWindowThreadProcessId(w,out pid);
      if(pid!=(uint)p.Id||!IsWindowVisible(w)||Class(w)!="#32770")return true;
      var info=new ModalProof{Hwnd=w.ToInt64(),Title=Text(w)};
      var b=new List<string>();var buttons=new List<ModalButton>();
      EnumChildWindows(w,delegate(IntPtr c,IntPtr n){
        uint childPid;GetWindowThreadProcessId(c,out childPid);
        if(childPid!=(uint)p.Id||GetAncestor(c,2)!=w)return true;
        string cls=Class(c);if(cls.Equals("static",StringComparison.OrdinalIgnoreCase)){string t=Text(c);if(!String.IsNullOrWhiteSpace(t))b.Add(t.Trim());}
        else if(cls.Equals("button",StringComparison.OrdinalIgnoreCase)){buttons.Add(new ModalButton{Hwnd=c.ToInt64(),Id=GetDlgCtrlID(c),Text=Text(c),Visible=IsWindowVisible(c),Enabled=IsWindowEnabled(c),Style=GetWindowLongPtr(c,-16).ToInt64()});}
        return true;
      },IntPtr.Zero);
      info.Body=String.Join("\n",b);info.Buttons=buttons.ToArray();
      info.HasOk=FindModalButton(info,1)!=null;info.HasCancel=FindModalButton(info,2)!=null;info.HasYes=FindModalButton(info,6)!=null;info.HasNo=FindModalButton(info,7)!=null;
      UIntPtr val;if(SendMessageTimeoutW(w,0x400,UIntPtr.Zero,IntPtr.Zero,3,1000,out val)!=IntPtr.Zero){ulong code=val.ToUInt64();if((code>>16&0xffff)==0x534b)info.DefaultButton=(int)(code&0xffff);}
      if(info.DefaultButton==0){foreach(var btn in buttons)if(btn.Visible&&btn.Enabled&&(btn.Style&15)==1)info.DefaultButton=btn.Id;}
      list.Add(info);return true;
    },IntPtr.Zero);return list.ToArray();
  }
  public static void Answer(Process p,string expected,ModalProof inspected,int button){
    Verify(p,expected);Need(button==1||button==2||button==6||button==7,"only known modal OK/cancel/yes/no");
    ModalProof fresh=null;foreach(var x in Modals(p,expected))if(x.Hwnd==inspected.Hwnd)fresh=x;
    Need(fresh!=null&&fresh.Title==inspected.Title&&fresh.Body==inspected.Body,"modal changed after inspection");
    var match=FindModalButton(fresh,button);if(match==null){
      var all=new List<string>();foreach(var x in fresh.Buttons)all.Add(x.Id+":"+x.Text+":visible="+x.Visible+":enabled="+x.Enabled);
      throw new InvalidOperationException("exact visible semantic modal button unavailable: "+String.Join(";",all));
    }
    var h=new IntPtr(match.Hwnd);uint pid;GetWindowThreadProcessId(h,out pid);
    Need(pid==(uint)p.Id&&GetAncestor(h,2)==new IntPtr(fresh.Hwnd)&&IsWindowVisible(h)&&IsWindowEnabled(h),"inspected actual modal button changed");
    UIntPtr val;Need(SendMessageTimeoutW(h,0xf5,UIntPtr.Zero,IntPtr.Zero,3,5000,out val)!=IntPtr.Zero,"owned modal click failed");
  }
  // Actual UI controls when the real production settings window is open.
  // No attempts to touch unrelated windows, foreground protection, or menu
  // internals. The owner-message path is labeled separately.
  public static string[] ControlEvidence(Process p,string expected,int id){
    Verify(p,expected);var r=new List<string>();EnumWindows(delegate(IntPtr w,IntPtr a){uint pid;GetWindowThreadProcessId(w,out pid);if(pid!=(uint)p.Id||!IsWindowVisible(w))return true;EnumChildWindows(w,delegate(IntPtr c,IntPtr z){uint child;GetWindowThreadProcessId(c,out child);if(child==(uint)p.Id&&GetDlgCtrlID(c)==id)r.Add(Class(c)+":"+Text(c)+":"+IsWindowEnabled(c));return true;},IntPtr.Zero);return true;},IntPtr.Zero);return r.ToArray();
  }
  static IntPtr UniqueControl(Process p,string expected,int id){
    Verify(p,expected);var hits=new List<IntPtr>();EnumWindows(delegate(IntPtr w,IntPtr a){uint pid;GetWindowThreadProcessId(w,out pid);if(pid!=(uint)p.Id||!IsWindowVisible(w))return true;EnumChildWindows(w,delegate(IntPtr c,IntPtr z){uint child;GetWindowThreadProcessId(c,out child);if(child==(uint)p.Id&&GetDlgCtrlID(c)==id&&IsWindowEnabled(c))hits.Add(c);return true;},IntPtr.Zero);return true;},IntPtr.Zero);
    return hits.Count==1?hits[0]:IntPtr.Zero;
  }
  public static bool CloseSettings(Process p,string expected,int uniqueControlId){
    var h=UniqueControl(p,expected,uniqueControlId);if(h==IntPtr.Zero)return false;
    var root=GetAncestor(h,2);uint pid;GetWindowThreadProcessId(root,out pid);return pid==(uint)p.Id&&PostMessageW(root,WM_CLOSE,UIntPtr.Zero,IntPtr.Zero);
  }
  public static bool SelectLegacyCombo(Process p,string expected,int id,int index){
    var h=UniqueControl(p,expected,id);if(h==IntPtr.Zero||Class(h)!="ComboBox"||index<0||index>2)return false;UIntPtr n;
    if(SendMessageTimeoutW(h,0x14e,new UIntPtr((uint)index),IntPtr.Zero,3,5000,out n)==IntPtr.Zero||n.ToUInt64()!=(ulong)index)return false;
    var root=GetAncestor(h,2);uint pid;GetWindowThreadProcessId(root,out pid);return pid==(uint)p.Id&&PostMessageW(root,0x111,new UIntPtr((uint)(id|(1<<16))),h);
  }
  public static bool ClickControl(Process p,string expected,int id){
    Verify(p,expected);var hits=new List<IntPtr>();EnumWindows(delegate(IntPtr w,IntPtr a){uint pid;GetWindowThreadProcessId(w,out pid);if(pid!=(uint)p.Id||!IsWindowVisible(w))return true;EnumChildWindows(w,delegate(IntPtr c,IntPtr z){uint child;GetWindowThreadProcessId(c,out child);if(child==(uint)p.Id&&GetDlgCtrlID(c)==id&&IsWindowEnabled(c))hits.Add(c);return true;},IntPtr.Zero);return true;},IntPtr.Zero);
    if(hits.Count!=1)return false;UIntPtr r;return SendMessageTimeoutW(hits[0],0xf5,UIntPtr.Zero,IntPtr.Zero,3,5000,out r)!=IntPtr.Zero;
  }
  // A genuine test-owned foreground window; no attempt to bypass foreground
  // protections. No physical desktop or other existing window is controlled.
  public static IntPtr MakeQuietFixture(bool full){
    int w=full?GetSystemMetrics(0):320,h=full?GetSystemMetrics(1):200;
    var x=CreateWindowExW(0,"STATIC","ChasePaw isolated QA fullscreen fixture",0x90000000,0,0,w,h,IntPtr.Zero,IntPtr.Zero,GetModuleHandleW(null),IntPtr.Zero);
    if(x==IntPtr.Zero)return x;ShowWindow(x,5);UpdateWindow(x);SetForegroundWindow(x);return x;
  }
  public static bool Foreground(IntPtr w){return w!=IntPtr.Zero&&GetAncestor(GetForegroundWindow(),2)==w;}
  public static bool CloseFixture(IntPtr w){return w==IntPtr.Zero||DestroyWindow(w);}
}
