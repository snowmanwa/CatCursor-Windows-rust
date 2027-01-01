// Native, cross-process QA for the exact candidate's existing visible Win32 settings controls.
// GitHub-hosted disposable user only. Never touches an unrelated HWND/desktop.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using System.Threading;

public static class V130LiveSettings {
  const string MainClass="CatCursorRust.ModernSettings.v4";
  [StructLayout(LayoutKind.Sequential)] public struct Rect {public int L,T,R,B;public int W{get{return R-L;}}public int H{get{return B-T;}}}
  [StructLayout(LayoutKind.Sequential)] struct Point{public int x,y;}
  [StructLayout(LayoutKind.Sequential)] struct ScrollInfo{public uint size,mask;public int min,max;public uint page;public int pos,track;}
  [StructLayout(LayoutKind.Sequential)] struct GuiInfo{public uint size,flags;public IntPtr active,focus,capture,menuOwner,moveSize,caret;public Rect caretRect;}
  [StructLayout(LayoutKind.Sequential)] struct BitmapHeader{public uint size;public int width,height;public ushort planes,bpp;public uint compression,imageSize;public int xppm,yppm;public uint used,important;}
  [StructLayout(LayoutKind.Sequential)] struct BitmapInfo{public BitmapHeader h;public uint color;}
  delegate bool EnumProc(IntPtr h,IntPtr q);
  [DllImport("user32")] static extern bool EnumWindows(EnumProc p,IntPtr q);
  [DllImport("user32")] static extern bool EnumChildWindows(IntPtr h,EnumProc p,IntPtr q);
  [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint p);
  [DllImport("user32")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32")] static extern bool IsWindowEnabled(IntPtr h);
  [DllImport("user32")] static extern bool IsWindow(IntPtr h);
  [DllImport("user32")] static extern bool IsChild(IntPtr p,IntPtr h);
  [DllImport("user32")] static extern int GetDlgCtrlID(IntPtr h);
  [DllImport("user32")] static extern IntPtr GetParent(IntPtr h);
  [DllImport("user32")] static extern IntPtr GetAncestor(IntPtr h,uint flag);
  [DllImport("user32")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32")] static extern IntPtr WindowFromPoint(Point p);
  [DllImport("user32",CharSet=CharSet.Unicode)] static extern int GetClassNameW(IntPtr h,StringBuilder b,int cap);
  [DllImport("user32",SetLastError=true)] static extern bool GetClientRect(IntPtr h,out Rect r);
  [DllImport("user32",SetLastError=true)] static extern bool GetWindowRect(IntPtr h,out Rect r);
  [DllImport("user32",SetLastError=true)] static extern bool ClientToScreen(IntPtr h,ref Point p);
  [DllImport("user32",SetLastError=true)] static extern bool GetScrollInfo(IntPtr h,int b,ref ScrollInfo s);
  [DllImport("user32",SetLastError=true)] static extern bool GetGUIThreadInfo(uint thread,ref GuiInfo g);
  [DllImport("user32",SetLastError=true)] static extern IntPtr SendMessageTimeoutW(IntPtr h,uint m,UIntPtr a,IntPtr b,uint f,uint t,out UIntPtr r);
  [DllImport("user32",EntryPoint="SendMessageTimeoutW",CharSet=CharSet.Unicode,SetLastError=true)] static extern IntPtr SendText(IntPtr h,uint m,UIntPtr a,[Out] StringBuilder b,uint f,uint t,out UIntPtr r);
  [DllImport("user32",SetLastError=true)] static extern bool PostMessageW(IntPtr h,uint m,UIntPtr a,IntPtr b);
  [DllImport("user32",SetLastError=true)] static extern bool SetWindowPos(IntPtr h,IntPtr after,int x,int y,int cx,int cy,uint flags);
  [DllImport("user32")] static extern uint GetDpiForWindow(IntPtr h);
  [DllImport("user32")] static extern IntPtr SetThreadDpiAwarenessContext(IntPtr c);
  [DllImport("user32",SetLastError=true)] static extern bool RedrawWindow(IntPtr h,IntPtr r,IntPtr region,uint flags);
  [DllImport("user32",SetLastError=true)] static extern IntPtr GetDC(IntPtr h);
  [DllImport("user32",SetLastError=true)] static extern int ReleaseDC(IntPtr h,IntPtr dc);
  [DllImport("gdi32",SetLastError=true)] static extern IntPtr CreateCompatibleDC(IntPtr src);
  [DllImport("gdi32",SetLastError=true)] static extern IntPtr CreateDIBSection(IntPtr dc,ref BitmapInfo b,uint usage,out IntPtr bits,IntPtr section,uint offset);
  [DllImport("gdi32",SetLastError=true)] static extern IntPtr SelectObject(IntPtr dc,IntPtr o);
  [DllImport("gdi32",SetLastError=true)] static extern bool DeleteObject(IntPtr h);
  [DllImport("gdi32",SetLastError=true)] static extern bool DeleteDC(IntPtr h);
  [DllImport("gdi32",SetLastError=true)] static extern bool GdiFlush();
  [DllImport("gdi32",SetLastError=true)] static extern bool BitBlt(IntPtr dc,int x,int y,int w,int h,IntPtr src,int sx,int sy,uint rop);
  [DllImport("user32",SetLastError=true)] static extern bool PrintWindow(IntPtr h,IntPtr dc,uint flags);
  public sealed class ControlProof{public long Hwnd,Parent;public int Id;public string ClassName,Name;public bool Visible,Enabled,FullyExposed;public Rect Screen;}
  public sealed class CaptureProof{public bool Captured;public string Mode,Path,Sha256,Reason;public int Width,Height;public uint Dpi;}
  public static void Need(bool b,string m){if(!b)throw new InvalidOperationException(m);}
  static string Cls(IntPtr h){var s=new StringBuilder(256);GetClassNameW(h,s,s.Capacity);return s.ToString();}
  static string Text(IntPtr h){var b=new StringBuilder(4096);UIntPtr r;Need(SendText(h,0x000d,new UIntPtr(4096),b,3,2000,out r)!=IntPtr.Zero,"actual native control text unavailable");return b.ToString();}
  static uint Pid(IntPtr h){uint p;GetWindowThreadProcessId(h,out p);return p;}
  static UIntPtr Send(IntPtr h,uint m,ulong a,IntPtr b){UIntPtr r;Need(SendMessageTimeoutW(h,m,new UIntPtr(a),b,3,4000,out r)!=IntPtr.Zero,"native message failed "+m+" HWND "+h);return r;}
  static Rect ClientScreen(IntPtr h){Rect r;Need(GetClientRect(h,out r),"client bounds");Point p=new Point(),q=new Point{x=r.R,y=r.B};Need(ClientToScreen(h,ref p)&&ClientToScreen(h,ref q),"client coordinates");return new Rect{L=p.x,T=p.y,R=q.x,B=q.y};}
  static Rect Bounds(IntPtr h){Rect r;Need(GetWindowRect(h,out r),"window rect");return r;}
  static bool Inside(Rect a,Rect b){return a.W>0&&a.H>0&&a.L>=b.L&&a.T>=b.T&&a.R<=b.R&&a.B<=b.B;}
  public static IntPtr Root(Process p,string exe){
    V120ThemeControl.Verify(p,exe);var a=new List<IntPtr>();
    EnumWindows(delegate(IntPtr w,IntPtr q){if(Pid(w)==(uint)p.Id&&Cls(w)==MainClass&&IsWindowVisible(w))a.Add(w);return true;},IntPtr.Zero);
    Need(a.Count<=1,"ambiguous actual v1.3 settings HWND");return a.Count==1?a[0]:IntPtr.Zero;
  }
  static IntPtr MustRoot(Process p,string exe){var w=Root(p,exe);Need(w!=IntPtr.Zero,"actual visible modern settings HWND not found");return w;}
  static IntPtr Find(IntPtr root,int id){
    var a=new List<IntPtr>();EnumChildWindows(root,delegate(IntPtr h,IntPtr q){if(Pid(h)==Pid(root)&&GetDlgCtrlID(h)==id)a.Add(h);return true;},IntPtr.Zero);
    Need(a.Count==1,"missing/duplicate actual native control ID "+id+" count="+a.Count);return a[0];
  }
  static IntPtr Panel(IntPtr root){var a=new List<IntPtr>();EnumChildWindows(root,delegate(IntPtr h,IntPtr q){if(Pid(h)==Pid(root)&&GetParent(h)==root&&Cls(h)=="CatCursorRust.ModernSettings.Panel.v4")a.Add(h);return true;},IntPtr.Zero);
    Need(a.Count==1,"actual settings scroll panel not found");return a[0];}
  static ControlProof Describe(IntPtr root,IntPtr h){
    IntPtr prior=SetThreadDpiAwarenessContext(new IntPtr(-4));
    try{Rect r=Bounds(h);var p=GetParent(h);var visible=IsWindowVisible(h);return new ControlProof{Hwnd=h.ToInt64(),Parent=p.ToInt64(),Id=GetDlgCtrlID(h),ClassName=Cls(h),Name=Text(h),Visible=visible,Enabled=IsWindowEnabled(h),FullyExposed=visible&&Inside(r,ClientScreen(p)),Screen=r};}
    finally{if(prior!=IntPtr.Zero)SetThreadDpiAwarenessContext(prior);}
  }
  public static ControlProof Control(Process p,string exe,int id){var r=MustRoot(p,exe);return Describe(r,Find(r,id));}
  public static ControlProof[] Controls(Process p,string exe,int[] ids){var root=MustRoot(p,exe);var a=new List<ControlProof>();foreach(int id in ids)a.Add(Describe(root,Find(root,id)));return a.ToArray();}
  static ScrollInfo State(IntPtr panel){var s=new ScrollInfo{size=(uint)Marshal.SizeOf(typeof(ScrollInfo)),mask=0x17};Need(GetScrollInfo(panel,1,ref s),"actual scrollbar state unavailable");return s;}
  public static int[] Scroll(Process p,string exe){var s=State(Panel(MustRoot(p,exe)));return new[]{s.min,s.max,(int)s.page,s.pos};}
  public static void ScrollCommand(Process p,string exe,int cmd){
    Need(cmd==0||cmd==1||cmd==2||cmd==3||cmd==6||cmd==7,"only actual scroll buttons/page/top/bottom");var root=MustRoot(p,exe);Send(Panel(root),0x115,(ulong)cmd,IntPtr.Zero);
  }
  static void Reveal(IntPtr root,IntPtr h){
    var prior=SetThreadDpiAwarenessContext(new IntPtr(-4));
    try{
    var parent=GetParent(h);Need(IsWindowVisible(h)&&IsWindowEnabled(h),"refuse hidden or disabled page/control "+GetDlgCtrlID(h));
    for(int i=0;i<100;i++){
      var d=Describe(root,h);if(d.FullyExposed)return;
      Need(parent==Panel(root),"non-scrollable control clipped: "+d.Id);
      var v=ClientScreen(parent);var before=State(parent).pos;
      Send(parent,0x115,d.Screen.T<v.T?0ul:1ul,IntPtr.Zero);
      Need(State(parent).pos!=before,"could not expose actual visible control "+d.Id);
    }
    throw new InvalidOperationException("actual scroll reveal exhausted");
    }finally{if(prior!=IntPtr.Zero)SetThreadDpiAwarenessContext(prior);}
  }
  public static ControlProof Click(Process p,string exe,int id){
    var root=MustRoot(p,exe);var h=Find(root,id);Need(Cls(h).Equals("Button",StringComparison.OrdinalIgnoreCase),"not a native Button "+id);
    Reveal(root,h);var proof=Describe(root,h);Need(proof.FullyExposed&&proof.Enabled,"control clipped/disabled: "+id);
    Send(h,0xf5,0,IntPtr.Zero);
    return proof;
  }
  public static void Slider(Process p,string exe,int value){
    Need(value>=10&&value<=100,"opacity bound");
    var root=MustRoot(p,exe);var h=Find(root,2150);
    Need(Cls(h).Equals("msctls_trackbar32",StringComparison.OrdinalIgnoreCase),"not actual opacity trackbar");
    Reveal(root,h);Send(h,0x405,1,new IntPtr(value));Need(Send(h,0x400,0,IntPtr.Zero).ToUInt64()==(ulong)value,"actual slider position");
    Send(GetParent(h),0x114,(ulong)(5|(value<<16)),h);
    Send(GetParent(h),0x114,(ulong)8,h);
  }
  public static int FocusId(Process p,string exe){
    var root=MustRoot(p,exe);uint pid;uint tid=GetWindowThreadProcessId(root,out pid);
    var g=new GuiInfo{size=(uint)Marshal.SizeOf(typeof(GuiInfo))};Need(GetGUIThreadInfo(tid,ref g),"actual UI thread focus unavailable");
    if(g.focus==IntPtr.Zero)return 0;
    if(Pid(g.focus)!=pid||!(root==g.focus||IsChild(root,g.focus)))return 0;
    Need(IsWindowVisible(g.focus),"actual focus retained on hidden page");return GetDlgCtrlID(g.focus);
  }
  public static uint Dpi(Process p,string exe){return GetDpiForWindow(MustRoot(p,exe));}
  public static void Resize(Process p,string exe,int w,int h){
    Need(w>=320&&w<=1200&&h>=260&&h<=1000,"QA native resize limit");var root=MustRoot(p,exe);Need(SetWindowPos(root,IntPtr.Zero,0,0,w,h,0x2|0x4|0x10),"actual settings resize failed");
  }
  public static void Close(Process p,string exe){
    var h=MustRoot(p,exe);Need(PostMessageW(h,0x10,UIntPtr.Zero,IntPtr.Zero),"actual settings close failed");
  }
  public static void CleanPaint(Process p,string exe){
    var h=Panel(MustRoot(p,exe));
    Need(RedrawWindow(h,IntPtr.Zero,IntPtr.Zero,0x1|0x4|0x80|0x100|0x400),"actual panel clean repaint failed");
  }
  static bool ScreenOwned(IntPtr root,Rect r){
    if(GetAncestor(GetForegroundWindow(),2)!=root||r.W<3||r.H<3)return false;
    for(int y=1;y<=9;y++)for(int x=1;x<=9;x++){
      var q=WindowFromPoint(new Point{x=r.L+(int)((long)r.W*x/10),y=r.T+(int)((long)r.H*y/10)});
      if(q==IntPtr.Zero||GetAncestor(q,2)!=root)return false;
    }
    return true;
  }
  static string Hash(byte[] b){using(var sha=SHA256.Create())return BitConverter.ToString(sha.ComputeHash(b)).Replace("-","").ToLowerInvariant();}
  static void WriteBmp(string path,byte[] bytes,int w,int h){
    using(var f=new BinaryWriter(File.Open(path,FileMode.CreateNew,FileAccess.Write))){
      f.Write((ushort)0x4d42);f.Write((uint)(54+bytes.Length));f.Write((uint)0);f.Write((uint)54);
      f.Write((uint)40);f.Write(w);f.Write(-h);f.Write((ushort)1);f.Write((ushort)32);
      f.Write((uint)0);f.Write((uint)bytes.Length);f.Write(0);f.Write(0);f.Write((uint)0);f.Write((uint)0);f.Write(bytes);
    }
  }
  public static CaptureProof Capture(Process p,string exe,bool panel,string path,bool allowPrint){
    var root=MustRoot(p,exe);var target=panel?Panel(root):root;
    var prior=SetThreadDpiAwarenessContext(new IntPtr(-4));
    IntPtr dc=IntPtr.Zero,screen=IntPtr.Zero,bm=IntPtr.Zero,old=IntPtr.Zero,bits=IntPtr.Zero;
    try{
      Rect bounds=ClientScreen(target);int w=bounds.W,h=bounds.H;
      Need(w>0&&h>0&&w<=3000&&h<=2500,"actual client dimensions");
      bool foreground=ScreenOwned(root,bounds);
      var r=new CaptureProof{Dpi=GetDpiForWindow(root),Width=w,Height=h};
      if(!foreground&&!allowPrint){r.Mode="UNTESTED_SCREEN_OCCLUDED";r.Reason="foreground/root or 9x9 actual hit test unavailable";return r;}
      dc=CreateCompatibleDC(IntPtr.Zero);Need(dc!=IntPtr.Zero,"screen capture DC");
      var info=new BitmapInfo{h=new BitmapHeader{size=40,width=w,height=-h,planes=1,bpp=32}};
      bm=CreateDIBSection(dc,ref info,0,out bits,IntPtr.Zero,0);Need(bm!=IntPtr.Zero&&bits!=IntPtr.Zero,"screen capture DIB");
      old=SelectObject(dc,bm);Need(old!=IntPtr.Zero&&old.ToInt64()!=-1,"screen capture selected DIB");
      byte[] bytes=new byte[checked(w*h*4)];
      Marshal.Copy(bytes,0,bits,bytes.Length);
      if(foreground){
        screen=GetDC(IntPtr.Zero);Need(screen!=IntPtr.Zero,"visible screen DC");
        Need(BitBlt(dc,0,0,w,h,screen,bounds.L,bounds.T,0x00cc0020),"actual foreground screen capture");
        r.Mode="VISIBLE_NATIVE_SCREEN";
        if(!ScreenOwned(root,bounds)){r.Mode="UNTESTED_SCREEN_OCCLUDED";r.Reason="foreground ownership changed during capture";return r;}
      }else{
        if(!PrintWindow(target,dc,1)){r.Mode="UNTESTED_PRINTWINDOW";r.Reason="native client PrintWindow unavailable";return r;}
        r.Mode="NATIVE_CLIENT_PRINTWINDOW_NOT_COMPOSITOR";
      }
      Need(GdiFlush(),"actual capture flush");Marshal.Copy(bits,bytes,0,bytes.Length);
      int diverse=0;int first=bytes[0]|(bytes[1]<<8)|(bytes[2]<<16);
      for(int i=0;i<bytes.Length;i+=4){if((bytes[i]|(bytes[i+1]<<8)|(bytes[i+2]<<16))!=first)diverse++;bytes[i+3]=255;}
      if(diverse<100){r.Mode="UNTESTED_EMPTY_NATIVE_CAPTURE";r.Reason="capture lacked client content";return r;}
      WriteBmp(path,bytes,w,h);r.Captured=true;r.Path=path;r.Sha256=Hash(bytes);return r;
    }finally{
      bool restored=old==IntPtr.Zero||old.ToInt64()==-1||SelectObject(dc,old)==bm;
      bool removed=bm==IntPtr.Zero||DeleteObject(bm);
      bool dcOk=dc==IntPtr.Zero||DeleteDC(dc);
      bool screenOk=screen==IntPtr.Zero||ReleaseDC(IntPtr.Zero,screen)==1;
      if(prior!=IntPtr.Zero)SetThreadDpiAwarenessContext(prior);
      Need(restored&&removed&&dcOk&&screenOk,"capture resource cleanup");
    }
  }
}
