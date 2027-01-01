using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

// Test harness only. Runs in a disposable hosted Windows runner, no code
// injection into ChasePaw, no setting or pointer shape changes. Actual cursor
// position is restored. A visible owned HWND and motion are required.
public static class V120SafeMotionProbe {
  private const string ClassName="CatCursorRust.Native.v1";
  private const int GWL_EXSTYLE=-20, WS_EX_LAYERED=0x80000;
  private const uint WM_NULL=0, WM_CLOSE=0x10, TH32CS_SNAPPROCESS=2;
  private static readonly CultureInfo Inv=CultureInfo.InvariantCulture;
  [StructLayout(LayoutKind.Sequential)] private struct POINT {public int x,y;}
  [StructLayout(LayoutKind.Sequential)] private struct RECT {public int l,t,r,b;}
  [StructLayout(LayoutKind.Sequential)] private struct IOCTR {public ulong reads,writes,other,readBytes,writeBytes,otherBytes;}
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)]
  private struct PE {public uint size,usage,pid;public UIntPtr heap;public uint module,threads,parent;public int priority;public uint flags;
    [MarshalAs(UnmanagedType.ByValTStr,SizeConst=260)] public string exe;}
  private delegate bool EnumProc(IntPtr w,IntPtr arg);
  [DllImport("user32",SetLastError=true)] private static extern bool GetCursorPos(out POINT p);
  [DllImport("user32",SetLastError=true)] private static extern bool SetCursorPos(int x,int y);
  [DllImport("user32")] private static extern int GetSystemMetrics(int n);
  [DllImport("user32")] private static extern bool EnumWindows(EnumProc proc,IntPtr arg);
  [DllImport("user32")] private static extern uint GetWindowThreadProcessId(IntPtr w,out uint pid);
  [DllImport("user32",CharSet=CharSet.Unicode)] private static extern int GetClassNameW(IntPtr w,StringBuilder text,int cap);
  [DllImport("user32",EntryPoint="GetWindowLongPtrW")] private static extern IntPtr GetWindowLongPtr(IntPtr w,int n);
  [DllImport("user32")] private static extern bool IsWindowVisible(IntPtr w);
  [DllImport("user32")] private static extern bool GetWindowRect(IntPtr w,out RECT r);
  [DllImport("user32")] private static extern IntPtr SendMessageTimeoutW(IntPtr w,uint msg,UIntPtr a,IntPtr b,uint flags,uint timeout,out UIntPtr result);
  [DllImport("user32")] private static extern bool PostMessageW(IntPtr w,uint msg,UIntPtr a,IntPtr b);
  [DllImport("user32")] private static extern uint GetGuiResources(IntPtr p,uint flags);
  [DllImport("kernel32",SetLastError=true)] private static extern bool GetSystemTimes(out ulong idle,out ulong kernel,out ulong user);
  [DllImport("kernel32")] private static extern IntPtr GetCurrentProcess();
  [DllImport("kernel32",SetLastError=true)] private static extern bool GetProcessTimes(IntPtr h,out long create,out long exit,out long kernel,out long user);
  [DllImport("kernel32",SetLastError=true)] private static extern bool QueryProcessCycleTime(IntPtr h,out ulong cycles);
  [DllImport("kernel32",SetLastError=true)] private static extern bool GetProcessIoCounters(IntPtr h,out IOCTR c);
  [DllImport("kernel32",CharSet=CharSet.Unicode,SetLastError=true)] private static extern bool QueryFullProcessImageNameW(IntPtr h,uint flags,StringBuilder path,ref uint size);
  [DllImport("kernel32",SetLastError=true)] private static extern IntPtr CreateToolhelp32Snapshot(uint flags,uint pid);
  [DllImport("kernel32",CharSet=CharSet.Unicode,SetLastError=true)] private static extern bool Process32FirstW(IntPtr snapshot,ref PE e);
  [DllImport("kernel32",CharSet=CharSet.Unicode,SetLastError=true)] private static extern bool Process32NextW(IntPtr snapshot,ref PE e);
  [DllImport("kernel32")] private static extern bool CloseHandle(IntPtr h);
  [DllImport("kernel32",CharSet=CharSet.Unicode,SetLastError=true)] private static extern IntPtr CreateWaitableTimerExW(IntPtr attrs,string name,uint flags,uint rights);
  [DllImport("kernel32",SetLastError=true)] private static extern bool SetWaitableTimer(IntPtr timer,ref long due,int period,IntPtr routine,IntPtr arg,bool resume);
  [DllImport("kernel32")] private static extern uint WaitForSingleObject(IntPtr handle,uint ms);

  public sealed class Result {
    public int Pid, Width, Height, WarmSeconds, ExpectedMotionTicks, ActualMotionTicks, MatchedCursorTicks, MissedMotionTicks, GuardPid;
    public long GuardKernelStart, GuardKernelEnd, GuardUserStart, GuardUserEnd;
    public ulong GuardCyclesStart,GuardCyclesEnd;
    public int VisibleLayerTicks, LayerBoundsChanges, ControlTimeouts, MaxChildCount, Samples;
    public long StartKernel100ns,EndKernel100ns,StartUser100ns,EndUser100ns;
    // Processor cycle counts are optional supplemental diagnostics; never normalized to CPU time.
    public ulong StartCycleCount, EndCycleCount;
    public ulong SystemIdleStart,SystemIdleEnd,SystemKernelStart,SystemKernelEnd,SystemUserStart,SystemUserEnd;
    public long DriverKernelStart,DriverKernelEnd,DriverUserStart,DriverUserEnd;
    public ulong StartReadBytes,EndReadBytes,StartReadOperations,EndReadOperations;
    public double EffectiveSeconds, CpuSeconds, ControlPingMaxMs, MotionPresentationUpdatesPerSecond;
    public bool CursorRestored, OwnedProcessClosed;
    public string ImagePath, ChildEvidence;
  }
  private static void Need(bool b,string why){if(!b)throw new InvalidOperationException(why);}
  private static string Image(Process p){
    var buf=new StringBuilder(32768);uint n=(uint)buf.Capacity;
    Need(QueryFullProcessImageNameW(p.Handle,0,buf,ref n),"cannot verify owned exe");
    return buf.ToString();
  }
  private static Tuple<IntPtr,IntPtr> Windows(int pid){
    IntPtr control=IntPtr.Zero,pet=IntPtr.Zero;long best=0;int controls=0;
    EnumWindows(delegate(IntPtr w,IntPtr unused){
      uint owner;GetWindowThreadProcessId(w,out owner);if(owner!=(uint)pid)return true;
      var sb=new StringBuilder(128);GetClassNameW(w,sb,sb.Capacity);
      if(sb.ToString()!=ClassName)return true;
      if((GetWindowLongPtr(w,GWL_EXSTYLE).ToInt64()&WS_EX_LAYERED)==0){controls++;control=w;return true;}
      RECT r;if(!IsWindowVisible(w)||!GetWindowRect(w,out r))return true;
      long area=(long)Math.Max(0,r.r-r.l)*Math.Max(0,r.b-r.t);
      if(area>best){best=area;pet=w;}return true;
    },IntPtr.Zero);
    if(controls!=1)control=IntPtr.Zero;
    return Tuple.Create(control,pet);
  }
  private static List<string> Children(int pid){
    var result=new List<string>();IntPtr snap=CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS,0);
    Need(snap.ToInt64()!=-1,"process snapshot failed");
    try{
      var e=new PE();e.size=(uint)Marshal.SizeOf(typeof(PE));
      if(Process32FirstW(snap,ref e)){do{if(e.parent==(uint)pid)result.Add(e.pid+":"+e.exe);}while(Process32NextW(snap,ref e));}
    }finally{CloseHandle(snap);}
    return result;
  }
  private static void CheckChildren(Process app,Process guard,string expected,Result output=null){
    var children=Children(app.Id);int want=(guard==null?0:1);
    Need(children.Count==want,"unexpected process child count: "+String.Join(";",children));
    if(guard!=null){
      Need(!guard.HasExited&&children[0].StartsWith(guard.Id+":",StringComparison.Ordinal),"recovery guard PID changed");
    }
    if(output!=null){output.MaxChildCount=Math.Max(output.MaxChildCount,children.Count);}
  }
  // 4s horizontal and 3s vertical periods -> exact 12s closed trajectory.
  // Fixed 60Hz planned ticks; missed ticks count as evidence, never hidden.
  private static POINT Planned(int i,int w,int h){
    double u=i/60.0;
    var p=new POINT();
    p.x=(int)Math.Round(w*0.50+w*0.22*Math.Sin(2*Math.PI*u/4));
    p.y=(int)Math.Round(h*0.54+h*0.18*Math.Sin(2*Math.PI*u/3));
    return p;
  }
  private static void WaitUntil(Stopwatch sw,double due,IntPtr timer){
    while(sw.Elapsed.TotalSeconds<due){
      double left=due-sw.Elapsed.TotalSeconds;
      long remaining=-Math.Max(1L,(long)Math.Ceiling(left*10000000.0));
      Need(SetWaitableTimer(timer,ref remaining,0,IntPtr.Zero,IntPtr.Zero,false),"cannot schedule motion tick");
      Need(WaitForSingleObject(timer,1000)==0,"motion timer failed");
    }
  }
  private static double Ping(IntPtr hwnd){
    UIntPtr ignored;var sw=Stopwatch.StartNew();
    return SendMessageTimeoutW(hwnd,WM_NULL,UIntPtr.Zero,IntPtr.Zero,3,500,out ignored)!=IntPtr.Zero?sw.Elapsed.TotalMilliseconds:-1;
  }
  private static void CPU(Process p,out long k,out long u){
    long create,exit;Need(GetProcessTimes(p.Handle,out create,out exit,out k,out u),"cannot measure process CPU clock");
  }
  private static ulong Cycles(Process p){ulong count;return QueryProcessCycleTime(p.Handle,out count)?count:0UL;}
  private static IOCTR Io(Process p){IOCTR c;Need(GetProcessIoCounters(p.Handle,out c),"cannot measure process I/O");return c;}
  private static void CheckImage(Process p,string expected){
    Need(!p.HasExited && String.Equals(Path.GetFullPath(Image(p)),Path.GetFullPath(expected),StringComparison.OrdinalIgnoreCase),"owned image/exited invariant");
  }
  private static string F(double n){return n.ToString("R",Inv);}
  private static void Motion(Process app,Process guard,string expectedPath,int seconds,bool measured,Result output,string csvFile,IntPtr control,IntPtr pet){
    Stopwatch clock=Stopwatch.StartNew();int prev=-1,expected=seconds*60,actual=0,matched=0,visible=0,changed=0;
    RECT prior=new RECT();bool hadPrior=false;int sampleSecond=-1;
    IntPtr timer=CreateWaitableTimerExW(IntPtr.Zero,null,2,0x1F0003);
    Need(timer!=IntPtr.Zero,"hosted high resolution motion timer refused");
    StreamWriter csv=measured?new StreamWriter(csvFile,false,new UTF8Encoding(false)):null;
    if(measured){
      output.ExpectedMotionTicks=expected;
      csv.WriteLine("pid,elapsed_s,kernel_100ns,user_100ns,private_bytes,working_bytes,thread_count,handle_count,gdi,user_handles,read_ops,read_bytes,children,control_ping_ms,layer_bounds,issued_ticks,verified_ticks,visible_ticks,bounds_changes,process_cycle_count,guard_cpu_100ns,guard_private_bytes,guard_cycles");
      clock.Restart();CPU(app,out output.StartKernel100ns,out output.StartUser100ns);
      output.StartCycleCount=Cycles(app);
      if(guard!=null){CPU(guard,out output.GuardKernelStart,out output.GuardUserStart);output.GuardCyclesStart=Cycles(guard);}
      Need(GetSystemTimes(out output.SystemIdleStart,out output.SystemKernelStart,out output.SystemUserStart),"system times unavailable");
      long dc,de;Need(GetProcessTimes(GetCurrentProcess(),out dc,out de,out output.DriverKernelStart,out output.DriverUserStart),"driver times unavailable");
      IOCTR first=Io(app);output.StartReadBytes=first.readBytes;output.StartReadOperations=first.reads;
    }
    try{
      while(true){
        if(app.HasExited)throw new InvalidOperationException("app exited during warm measurement");
        double t=clock.Elapsed.TotalSeconds;if(t>=seconds)break;
        int tick=Math.Min(expected-1,(int)(t*60.0));
        if(tick==prev){WaitUntil(clock,(prev+1)/60.0,timer);continue;}
        prev=tick;POINT p=Planned(tick,output.Width,output.Height);
        Need(SetCursorPos(p.x,p.y),"SetCursorPos failed in hosted desktop");
        POINT check;Need(GetCursorPos(out check),"GetCursorPos failed");
        actual++;if(Math.Abs(check.x-p.x)<=1&&Math.Abs(check.y-p.y)<=1)matched++;
        RECT r;if(IsWindowVisible(pet)&&GetWindowRect(pet,out r)){
          visible++;
          if(hadPrior&&(r.l!=prior.l||r.t!=prior.t||r.r!=prior.r||r.b!=prior.b))changed++;
          prior=r;hadPrior=true;
        }
        int secondsFloor=(int)t;
        if(measured&&secondsFloor>sampleSecond){
          sampleSecond=secondsFloor;app.Refresh();
          long k,u;CPU(app,out k,out u);IOCTR io=Io(app);
          CheckChildren(app,guard,expectedPath,output);
          long gk=0,gu=0,gmem=0;ulong gc=0;
          if(guard!=null){guard.Refresh();CPU(guard,out gk,out gu);gmem=guard.PrivateMemorySize64;gc=Cycles(guard);}
          double ping=Ping(control);
          if(ping<0){output.ControlTimeouts++;}else output.ControlPingMaxMs=Math.Max(output.ControlPingMaxMs,ping);
          string bounds=hadPrior?prior.l+":"+prior.t+":"+prior.r+":"+prior.b:"";
          csv.WriteLine(String.Join(",",new string[]{app.Id.ToString(Inv),F(t),k.ToString(Inv),u.ToString(Inv),
            app.PrivateMemorySize64.ToString(Inv),app.WorkingSet64.ToString(Inv),app.Threads.Count.ToString(Inv),app.HandleCount.ToString(Inv),
            GetGuiResources(app.Handle,0).ToString(Inv),GetGuiResources(app.Handle,1).ToString(Inv),io.reads.ToString(Inv),io.readBytes.ToString(Inv),
            output.MaxChildCount.ToString(Inv),F(ping),bounds,actual.ToString(Inv),matched.ToString(Inv),visible.ToString(Inv),changed.ToString(Inv),Cycles(app).ToString(Inv),(gk+gu).ToString(Inv),gmem.ToString(Inv),gc.ToString(Inv)}));
          output.Samples++;csv.Flush();
        }
      }
      if(measured){
        CPU(app,out output.EndKernel100ns,out output.EndUser100ns);output.EffectiveSeconds=clock.Elapsed.TotalSeconds;
        output.EndCycleCount=Cycles(app);
        if(guard!=null){CPU(guard,out output.GuardKernelEnd,out output.GuardUserEnd);output.GuardCyclesEnd=Cycles(guard);}
        Need(GetSystemTimes(out output.SystemIdleEnd,out output.SystemKernelEnd,out output.SystemUserEnd),"system times unavailable");
        long dc,de;Need(GetProcessTimes(GetCurrentProcess(),out dc,out de,out output.DriverKernelEnd,out output.DriverUserEnd),"driver times unavailable");
        IOCTR end=Io(app);output.EndReadBytes=end.readBytes;output.EndReadOperations=end.reads;
        output.CpuSeconds=((output.EndKernel100ns-output.StartKernel100ns)+(output.EndUser100ns-output.StartUser100ns))/10000000.0;
        output.ActualMotionTicks=actual;output.MatchedCursorTicks=matched;output.MissedMotionTicks=expected-actual;
        output.VisibleLayerTicks=visible;output.LayerBoundsChanges=changed;output.MotionPresentationUpdatesPerSecond=changed/output.EffectiveSeconds;
      }
      Need(actual>=expected*0.95 && matched>=actual*0.99 && visible>=actual*0.95 && changed>=seconds*5,
            "insufficient actual injected trajectory/owned window movement: ticks="+actual+" matched="+matched+" visible="+visible+" changes="+changed+" expected="+expected);
      if(measured)Need(output.EffectiveSeconds>=seconds && output.EffectiveSeconds<seconds+2 && output.Samples>=seconds-1 && output.ControlTimeouts==0 && output.MaxChildCount==(guard==null?0:1),
        "invalid stable window timing/control/process evidence");
    }finally{if(csv!=null)csv.Dispose();CloseHandle(timer);}
  }
  public static Result Measure(Process p,string expected,int warmSeconds,int measureSeconds,string csv,int guardPid){
    Process guard=guardPid>0?Process.GetProcessById(guardPid):null;
    if(guard!=null)CheckImage(guard,expected);
    Need(warmSeconds==12&&(measureSeconds==12),"short diagnostic must use a full closed trajectory per phase");
    CheckImage(p,expected);POINT original;Need(GetCursorPos(out original),"no actual interactive cursor");
    Tuple<IntPtr,IntPtr> win=null;var waiting=Stopwatch.StartNew();
    do{win=Windows(p.Id);if(win.Item1!=IntPtr.Zero&&win.Item2!=IntPtr.Zero)break;Thread.Sleep(100);}while(waiting.Elapsed.TotalSeconds<20&&!p.HasExited);
    Need(win.Item1!=IntPtr.Zero&&win.Item2!=IntPtr.Zero,"owned visible pet/control HWND unavailable in runner");
    CheckChildren(p,guard,expected);
    var result=new Result();result.Pid=p.Id;result.Width=GetSystemMetrics(0);result.Height=GetSystemMetrics(1);result.WarmSeconds=warmSeconds;result.GuardPid=guardPid;result.ImagePath=Image(p);result.ChildEvidence="";
    Need(result.Width>=800&&result.Height>=600,"desktop too small for fixed visible motion");
    try{
      Motion(p,guard,expected,warmSeconds,false,result,csv,win.Item1,win.Item2);
      Motion(p,guard,expected,measureSeconds,true,result,csv,win.Item1,win.Item2);
      CheckChildren(p,guard,expected,result);
      CheckImage(p,expected);
      return result;
    }finally{
      result.CursorRestored=SetCursorPos(original.x,original.y);
      POINT p0;if(result.CursorRestored&&GetCursorPos(out p0))result.CursorRestored=(p0.x==original.x&&p0.y==original.y);
      if(guard!=null)guard.Dispose();
    }
  }
  public static bool CloseOwned(Process p,string expected){
    if(p.HasExited)return true;
    CheckImage(p,expected);var w=Windows(p.Id).Item1;
    return w!=IntPtr.Zero&&PostMessageW(w,WM_CLOSE,UIntPtr.Zero,IntPtr.Zero)&&p.WaitForExit(15000);
  }
}
