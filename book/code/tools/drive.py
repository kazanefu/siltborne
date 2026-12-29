# Runs the real exe in its own hidden console, injects key/mouse records, reads the screen back.
# Windows only. Usage: python tools/drive.py target\release\siltborne.exe target\drive.log
import ctypes as C, subprocess, sys, time
from ctypes import wintypes as W
k=C.WinDLL('kernel32',use_last_error=True)
class KEY(C.Structure): _fields_=[('down',W.BOOL),('rep',W.WORD),('vk',W.WORD),('sc',W.WORD),('ch',W.WCHAR),('ctl',W.DWORD)]
class COORD(C.Structure): _fields_=[('x',C.c_short),('y',C.c_short)]
class MOUSE(C.Structure): _fields_=[('pos',COORD),('btn',W.DWORD),('ctl',W.DWORD),('flags',W.DWORD)]
class U(C.Union): _fields_=[('k',KEY),('m',MOUSE)]
class REC(C.Structure): _fields_=[('t',W.WORD),('u',U)]
class SR(C.Structure): _fields_=[('l',C.c_short),('t',C.c_short),('r',C.c_short),('b',C.c_short)]
class INFO(C.Structure): _fields_=[('size',COORD),('cur',COORD),('attr',W.WORD),('win',SR),('max',COORD)]
k.CreateFileW.restype=W.HANDLE; k.CreateFileW.argtypes=[W.LPCWSTR,W.DWORD,W.DWORD,C.c_void_p,W.DWORD,W.DWORD,W.HANDLE]
k.WriteConsoleInputW.argtypes=[W.HANDLE,C.c_void_p,W.DWORD,C.c_void_p]
k.GetConsoleScreenBufferInfo.argtypes=[W.HANDLE,C.c_void_p]
k.ReadConsoleOutputCharacterW.argtypes=[W.HANDLE,W.LPWSTR,W.DWORD,COORD,C.c_void_p]
k.GetConsoleMode.argtypes=[W.HANDLE,C.c_void_p]
log=open(sys.argv[2],'w',encoding='utf8')
si=subprocess.STARTUPINFO(); si.dwFlags=1; si.wShowWindow=0
k.FreeConsole()
p=subprocess.Popen(['cmd','/k','mode con cols=110 lines=36'],creationflags=0x10,startupinfo=si)
time.sleep(1); assert k.AttachConsole(p.pid)
def h(n): return k.CreateFileW(n,0xC0000000,3,None,3,0,None)
I=h('CONIN$')
def send(r): n=W.DWORD(); assert k.WriteConsoleInputW(I,C.byref(r),1,C.byref(n)),C.get_last_error()
def key(ch,vk,down,ctl=0): r=REC(1); r.u.k=KEY(down,1,vk,0,ch,ctl); send(r)
def tap(ch,vk,ctl=0): key(ch,vk,1,ctl); time.sleep(.08); key(ch,vk,0,ctl); time.sleep(.15)
def mouse(x,y,b,f): r=REC(2); r.u.m=MOUSE(COORD(x,y),b,0,f); send(r)
def screen(tag):
    O=h('CONOUT$'); i=INFO(); k.GetConsoleScreenBufferInfo(O,C.byref(i)); w=i.size.x; out=[]
    for y in range(i.win.t,i.win.b+1):
        b=C.create_unicode_buffer(w+1); n=W.DWORD(); k.ReadConsoleOutputCharacterW(O,b,w,COORD(0,y),C.byref(n)); out.append(b.value.rstrip())
    k.CloseHandle(O); t='\n'.join(out); log.write(f'--- {tag} {w}x{len(out)}\n{t}\n'); log.flush(); return t
def mode(): m=W.DWORD(); k.GetConsoleMode(I,C.byref(m)); return m.value
before=mode()
for c in f'"{sys.argv[1]}" --seed 3 --mute\r': key(c,0x0D if c=='\r' else 0,1); key(c,0,0)
time.sleep(3); t=screen('title'); ok={}
ok['title']='心火' in t
tap('\r',0x0D); time.sleep(1); t=screen('play'); ok['play']='耐久' in t
tap('\t',9); time.sleep(.4); t=screen('edit'); ok['edit']='ノズル整備' in t; tap('\t',9)
mouse(80,10,0,1); mouse(80,10,1,0); time.sleep(.6); t=screen('fire'); ok['mouse fire']='圧力 100 ' not in t or '..' in t; mouse(80,10,0,0)
key('d',0x44,1); time.sleep(.6); key('d',0x44,0); key(' ',0x20,1); time.sleep(.5); screen('jet'); key(' ',0x20,0)
tap('b',0x42); tap('2',0x32); mouse(5,5,1,0); mouse(5,5,0,0); time.sleep(.3); t=screen('codex'); ok['codex click']='頭上' in t
mouse(5,5,0xFF880000,4); time.sleep(.3); t=screen('codex wheel'); ok['codex wheel']='赤く光った' in t; tap('b',0x42)
tap('m',0x4D); time.sleep(.3); t=screen('map'); ok['map']='探査図' in t; tap('m',0x4D)
tap('\x1b',0x1B); time.sleep(.3); t=screen('pause'); ok['pause']='一時停止' in t
key('\x03',0x43,1,8); time.sleep(1.5); t=screen('after quit')
for c in 'echo CODE=%errorlevel%\r': key(c,0x0D if c=='\r' else 0,1); key(c,0,0)
time.sleep(.7); t=screen('shell'); ok['clean exit']='CODE=0' in t; ok['mode restored']=mode()==before
log.write(repr(ok)+'\n'); log.close(); subprocess.run(['taskkill','/PID',str(p.pid),'/T','/F'],capture_output=True)
