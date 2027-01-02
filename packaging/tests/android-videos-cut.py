import subprocess,os
src='p53243254354-videos'; font='/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf'
O=1.55
V={
'playback':dict(
 taps=[(5.90,540,1095),(8.05,400,1228),(15.13,346,1068),(33.50,932,747),(36.55,932,747),(40.75,400,690)],
 caps=[(0,'The user opens a video in plaa'),(18.6,'The video plays'),(26.4,'The user leaves plaa.|The video plays on.'),(29.6,"plaa's controls are|in the notifications"),(34.8,'The user pauses it'),(37.9,'The user plays it again'),(42.0,'Tapping it returns to plaa')],
 keep=[(5.5,11),(12.5,14.5),(16.3,27.8),(29.2,40.2),(41.8,49.8)]),
'recording':dict(
 taps=[(4.12,540,1631),(9.6,540,1316),(16.10,893,1705),(22.3,540,1316),(25.65,540,1640),(32.45,540,1206),(38.7,540,1771),(62.5,298,976)],
 caps=[(0,'The user taps Record Screen'),(7,'Android asks about notifications'),(12.5,'Android asks about|sharing the screen'),(18.5,'Nothing is recorded yet.|The user adds a microphone.'),(29,'Android asks about|the microphone'),(34.9,'The user starts recording'),(41.8,'plaa records the screen and|microphone behind other apps'),(59,'A notification shows it, and|the user stops it there'),(65,'The recording has stopped'),(69,'The recording is saved|on the phone')],
 keep=[(5,9.8),(11.2,14.5),(17,20.5),(23,28.3),(30,31),(33.3,37.5),(39.5,43.5),(46.3,47.5),(51,57.3),(58.7,61),(63.3,66.7),(69.6,74.5)]),
}
subprocess.run(['convert','-size','90x90','xc:none','-fill','rgba(230,40,40,0.55)','-stroke','white','-strokewidth','4','-draw','circle 45,45 45,5','cut/dot.png'],check=True)
for n,v in V.items():
    f=f"[0:v]fps=30,pad=720:{1810 if n=='playback' else 1760}:0:160:0x1b2436[b];"; cur='b'
    k=720/1080
    for i,(t,x,y) in enumerate(v['taps']):
        f+=f"[{cur}][1:v]overlay={x*k-45:.0f}:{y*k-45+160:.0f}:enable='between(t,{t+O:.2f},{t+O+.5:.2f})'[o{i}];"; cur=f'o{i}'
    d=[]
    for i,(t,c) in enumerate(v['caps']):
        e=v['caps'][i+1][0] if i+1<len(v['caps']) else 999
        ls=c.split('|')
        for j,l in enumerate(ls):
            p=f'cut/{n}{i}{j}.txt'; open(p,'w').write(l)
            y=80-22*len(ls)+44*j+4
            d.append(f"drawtext=fontfile={font}:textfile={p}:fontsize=34:fontcolor=white:x=(w-tw)/2:y={y}:enable='gte(t,{t})*lt(t,{e})'")
    if n=='playback':
        open('cut/credit.txt','w').write('Film: Big Buck Bunny, © 2008 Blender Foundation, CC BY 3.0')
        d.append(f"drawtext=fontfile={font.replace('-Bold','')}:textfile=cut/credit.txt:fontsize=20:fontcolor=white:x=(w-tw)/2:y=1775")
    f+=f"[{cur}]"+','.join(d)+",select='"+'+'.join(f'between(t,{a},{b})' for a,b in v['keep'])+"',setpts=N/30/TB[v]"
    out=f'cut/{n}.mp4'
    subprocess.run(['ffmpeg','-v','error','-y','-i',f'{src}/{n}.mp4','-i','cut/dot.png','-filter_complex',f,'-map','[v]','-r','30','-c:v','libx264','-crf','20','-preset','slow','-pix_fmt','yuv420p','-movflags','+faststart','-map_metadata','-1',out],check=True)
    print(out,subprocess.run(['ffprobe','-v','error','-show_entries','format=duration,size','-of','csv=p=0',out],capture_output=True,text=True).stdout)
    subprocess.run(['ffmpeg','-v','error','-y','-i',out,'-vf','fps=2,scale=150:-2,tile=14x8','-frames:v','1',f'cut/{n}.png'],check=True)
