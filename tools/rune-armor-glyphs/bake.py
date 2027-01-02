"""Bakes rune-armor/glyph-data.mjs.

 1. RUNE / RUNE_BOLD: original monoline techno face, defined here as centre-line skeletons (cap height
    100, y down, baseline 0) and expanded to outlines with skia-pathops.
 2. SERIF: glyphs of Crimson Pro and STIX Two Text (OFL 1.1) read from the @fontsource woff2 files.

Regenerate (only needed when the lettering itself changes):
  pip install fonttools==4.69.1 brotli skia-pathops==0.9.2
  npm install --prefix <dir> @fontsource/crimson-pro@6.0.3 @fontsource/stix-two-text@6.0.2
  python3 tools/rune-armor-glyphs/bake.py <dir>
"""
import math, sys
from pathlib import Path
import pathops
from fontTools.ttLib import TTFont
from fontTools.pens.basePen import BasePen
FONTS=Path(sys.argv[1])
OUT=Path(__file__).resolve().parents[2]/'models/casio-fx580vnx/faceplates/rune-armor/glyph-data.mjs'
K=.5523
J={'m':pathops.LineJoin.MITER_JOIN,'r':pathops.LineJoin.ROUND_JOIN}

def trace(pts,closed):
    """polyline with optional corner radius per point -> pathops.Path"""
    p=pathops.Path();pen=p.getPen();n=len(pts);segs=[]
    for i,q in enumerate(pts):
        x,y=q[:2];r=q[2] if len(q)>2 else 0
        if r and (closed or 0<i<n-1):
            a=pts[i-1];b=pts[(i+1)%n];out=[]
            for t in(a,b):
                d=math.hypot(t[0]-x,t[1]-y);out.append((x+(t[0]-x)*r/d,y+(t[1]-y)*r/d))
            segs.append(out)
        else: segs.append([(x,y)])
    for i,s in enumerate(segs):
        if i==0: pen.moveTo(s[-1])
        else: curve(pen,pts[i],s)
    if closed: curve(pen,pts[0],segs[0]);pen.closePath()
    else: pen.endPath()
    return p
def curve(pen,c,s):
    pen.lineTo(s[0])
    if len(s)==2:
        f=lambda e:(e[0]+(c[0]-e[0])*K,e[1]+(c[1]-e[1])*K)
        pen.curveTo(f(s[0]),f(s[1]),s[1])
def union(ps):
    o=pathops.Path()
    for p in ps:o.addPath(p)
    o.simplify(fix_winding=True);return o
def clip(p,y0,y1):
    r=pathops.Path();pen=r.getPen()
    for i,c in enumerate([(-500,y0),(500,y0),(500,y1),(-500,y1)]): (pen.moveTo if i==0 else pen.lineTo)(c)
    pen.closePath();return pathops.op(p,r,pathops.PathOp.INTERSECTION)
def disc(cx,cy,r):
    p=pathops.Path();pen=p.getPen();k=r*.5523
    pen.moveTo((cx+r,cy));pen.curveTo((cx+r,cy+k),(cx+k,cy+r),(cx,cy+r));pen.curveTo((cx-k,cy+r),(cx-r,cy+k),(cx-r,cy))
    pen.curveTo((cx-r,cy-k),(cx-k,cy-r),(cx,cy-r));pen.curveTo((cx+k,cy-r),(cx+r,cy-k),(cx+r,cy));pen.closePath();return p

def rune(w):
    """returns {char:(lsb, width, rsb, path)}"""
    h=w/2;T=-100+h;B=-h;X=-75+h;G={}
    def st(*pts,closed=False,j='m'):
        p=trace(pts,closed);p.stroke(w,pathops.LineCap.BUTT_CAP,J[j],6);p.convertConicsToQuads(.1);return p
    def add(ch,W,l,r,*ps,c=None):
        p=union(ps)
        if c:p=union([clip(p,*c)])
        G[ch]=(l,W,r,p)
    cap=(-100,0);c=16;L=h
    W=66;R=W-h;add('C',W,9,6,st((W,T),(L,T,c),(L,B,c),(W,B)))
    W=71;R=W-h;add('O',W,8,8,st((L,T,c),(R,T,c),(R,B,c),(L,B,c),closed=True))
    add('D',W,9,8,st((L,T),(R,T,c),(R,B,c),(L,B),closed=True))
    add('U',W,9,9,st((L,-100),(L,B,c),(R,B,c),(R,-100)))
    add('N',W,8,8,st((L,0),(L,T),(R,B),(R,-100),j='r'))
    add('H',W,9,9,st((L,-100),(L,0)),st((R,-100),(R,0)),st((L,-51),(R,-51)))
    add('G',W,8,8,st((W-1,T),(L,T,c),(L,B,c),(R,B,c),(R,-51),(W*.56,-51)))
    W=66;R=W-h;M=-51;add('S',W,7,7,st((W-3,T),(L,T,c),(L,M,c),(R,M,c),(R,B,c),(1,B)))
    W=63;add('E',W,8,6,st((W,T),(L,T,c),(L,B,c),(W,B)),st((L,-50),(W-2,-50)))
    add('F',W,9,5,st((W,T),(L,T,c),(L,0)),st((L,-46),(W-3,-46)))
    W=61;add('L',W,9,4,st((L,-100),(L,B,c),(W,B)))
    W=70;R=W-h;add('P',W,9,7,st((L,0),(L,T),(R,T,c),(R,-43,c),(L,-43)))
    add('R',W,9,6,st((L,0),(L,T),(R,T,c),(R,-46,c),(L,-46)),st((W*.36,-50),(W-h*1.3+6,7)),c=cap)
    W=67;add('T',W,3,3,st((0,T),(W,T)),st((W/2,T),(W/2,0)))
    W=17;add('I',W,9,9,st((W/2,-100),(W/2,0)))
    W=68;R=W-h;add('B',W,9,7,st((L,T),(R-2,T,c-2),(R-2,M,c-2),(L,M),closed=True),st((L,M),(R,M,c-1),(R,B,c-1),(L,B),closed=True))
    W=99;R=W-h;add('M',W,9,9,st((L,0),(L+1,T),(W/2,B),(R-1,T),(R,0),j='r'),c=cap)
    def wedge(W,y0,y1,k=1.07):  # two legs meeting at (W/2, y0), ending on y1 exactly W apart
        a=(y1-y0)/(W/2-h*k);f=1.25
        return st((W/2-(W/2-h*k)*f,y0+(y1-y0)*f),(W/2,y0),(W/2+(W/2-h*k)*f,y0+(y1-y0)*f),j='r')
    W=85;add('A',W,2,1,wedge(W,T+1,0),st((W*.25,-30),(W*.75,-30)),c=cap)
    W=83;add('V',W,2,2,wedge(W,B-1,-100),c=cap)
    def cross(W,top):
        d=h*1.2;e=.2;return [st((d-(W-2*d)*e,top*(1+e)),(W-d+(W-2*d)*e,-top*e)),st((W-d+(W-2*d)*e,top*(1+e)),(d-(W-2*d)*e,-top*e))]
    W=78;add('X',W,3,3,*cross(W,-100),c=cap)
    W=70;add('x',W,3,3,*cross(W,-75),c=(-75,0))
    # digits
    c=17
    W=71;R=W-h;add('0',W,8,8,st((L,T,c),(R,T,c),(R,B,c),(L,B,c),closed=True))
    W=29;add('1',W,3,9,st((0,T),(W-h,T),(W-h,0)))
    W=66;R=W-h;M=-49.5;add('2',W,7,7,st((0,T),(R,T,c),(R,M,c),(L,M,c),(L,B),(W,B)))
    M=-51;add('3',W,7,8,st((0,T),(R-1,T,c),(R-1,M,c-1),(W*.3,M)),st((W*.3,M),(R,M,c-1),(R,B,c),(0,B)))
    W=77;add('4',W,4,4,st((W*.765,0),(W*.765,T),(W*.765,-100)),st((W*.765,T),(W*.6,T)),st((W,-34),(h+1,-34,5),(53,-106)),c=cap)
    W=66;R=W-h;add('5',W,8,7,st((W-1,T),(L,T),(L,-55.5),(R,-55.5,c),(R,B,c),(0,B)))
    W=71;R=W-h;add('6',W,8,7,st((W-3,T),(L,T,c),(L,B,c),(R,B,c),(R,-56,c),(L,-56)))
    add('9',W,7,8,st((3,B),(R,B,c),(R,T,c),(L,T,c),(L,-44,c),(R,-44)))
    M=-51;add('8',W,8,8,st((L,T,c),(R,T,c),(R,M,c-1),(L,M,c-1),closed=True),st((L,M,c-1),(R,M,c-1),(R,B,c),(L,B,c),closed=True))
    W=68;add('7',W,6,5,st((0,T),(W-h,T,7),(W-h-1,-82,6),(W*.33,6)),c=cap)
    # lowercase
    c=14
    W=60;R=W-h;add('n',W,8,8,st((L,0),(L,X,c),(R,X,c),(R,0)))
    add('o',W,8,8,st((L,X,c),(R,X,c),(R,B,c),(L,B,c),closed=True))
    add('a',W,6,8,st((3,X),(R,X,c),(R,B,c),(L,B,c-2),(L,-42,c-2),(R,-42)))
    add('e',W,8,6,st((W-2,B),(L,B,c),(L,X,c),(R,X,c),(R,-37,8),(L,-30)))
    add('b',W,8,8,st((L,-100),(L,B,c),(R,B,c),(R,X,c),(L,X)))
    add('d',W,8,8,st((R,-100),(R,B,c),(L,B,c),(L,X,c),(R,X)))
    add('g',W,8,8,st((L,X,c),(R,X,c),(R,B),(L,B,c),closed=True),st((R,-30),(R,27-h,c),(3,27-h)))
    W=53;add('c',W,8,5,st((W,X),(L,X,c),(L,B,c),(W,B)))
    W=55;R=W-h;M=-37.5;q=min(c,(M-X)/2+1);add('s',W,6,7,st((W-3,X),(L,X,q),(L,M,q),(R,M,q),(R,B,q),(0,B)))
    W=29;add('r',W,8,2,st((L,0),(L,X,c),(W,X)))
    add('t',W,7,3,st((L,-100),(L,0)),st((L,X),(W,X)))
    W=47;add('f',W,2,1,st((W,T),(.43*W,T,c-2),(.43*W,0)),st((0,X),(W-5,X)))
    W=17;add('l',W,8,8,st((W/2,-100),(W/2,0)))
    add('i',W,8,8,st((W/2,-75),(W/2,0)),disc(W/2,-90,w*.57))
    # signs
    W=62;add('−',W,8,8,st((0,-50),(W,-50)))
    W=36;add('-',W,6,6,st((0,-43),(W,-43)))
    W=71;add('+',W,8,8,st((0,-47),(W,-47)),st((W/2,-47-W/2),(W/2,-47+W/2)))
    W=85;add('÷',W,8,8,st((0,-47),(W,-47)),disc(W/2,-80,w*.58),disc(W/2,-14,w*.58))
    W=80;add('#',W,4,4,st((15,8),(38,-108)),st((42,8),(65,-108)),st((7,-67),(W,-67)),st((0,-33),(W-7,-33)),c=cap)
    W=108;l=w*.9;v=l/2
    def sl(*pts,closed=False):
        p=trace(pts,closed);p.stroke(l,pathops.LineCap.BUTT_CAP,J['m'],6);p.convertConicsToQuads(.1);return p
    add('%',W,4,4,sl((v,-100+v,11),(42-v,-100+v,11),(42-v,-48-v,11),(v,-48-v,11),closed=True),
        sl((W-42+v,-52+v,11),(W-v,-52+v,11),(W-v,-v,11),(W-42+v,-v,11),closed=True),sl((21,7),(89,-107)),c=cap)
    def thin(t,*pts,closed=False):
        p=trace(pts,closed);p.stroke(t,pathops.LineCap.BUTT_CAP,J['m'],6);p.convertConicsToQuads(.1);return p
    W=52;add('/',W,-4,-4,thin(w*.8,(1,10),(W-1,-116)),c=(-104,8))
    # slanted sans "d" of d/dx: oval bowl, plain stem
    def oval(t,cx,cy,rx,ry,k):  # sheared ellipse outline
        p=pathops.Path();pen=p.getPen();u=K;f=lambda a,b:(cx+rx*a-k*ry*b,cy+ry*b)
        pen.moveTo(f(1,0))
        for q in([(1,u),(u,1),(0,1)],[(-u,1),(-1,u),(-1,0)],[(-1,-u),(-u,-1),(0,-1)],[(u,-1),(1,-u),(1,0)]): pen.curveTo(*[f(*e) for e in q])
        pen.closePath();p.stroke(t,pathops.LineCap.BUTT_CAP,J['r'],6);p.convertConicsToQuads(.1);return p
    t=w*.84;W=70;add('\U0001d451',W,4,0,thin(t,(W-7,-118),(W-7-116*.17,6)),oval(t,30,-37.5,22,37.5-t/2,.15),c=(-112,0))
    W=36
    def paren(f):
        return st((f(W+1),-129),(f(-24),-50.5,88),(f(W+1),28))
    add('(',W,8,4,paren(lambda x:x),c=(-117,16))
    add(')',W,4,8,paren(lambda x:W-x),c=(-117,16))
    return G

class Fmt(BasePen):
    def __init__(s,f):super().__init__(None);s.o=[];s.f=f;s.pts=[]
    def p(s,q):
        q=s.f(q);s.pts.append(q);return f'{num(q[0])} {num(q[1])}'
    def _moveTo(s,a):s.o.append('M'+s.p(a))
    def _lineTo(s,a):s.o.append('L'+s.p(a))
    def _curveToOne(s,a,b,c):s.o.append(f'C{s.p(a)} {s.p(b)} {s.p(c)}')
    def _qCurveToOne(s,a,b):s.o.append(f'Q{s.p(a)} {s.p(b)}')
    def _closePath(s):s.o.append('Z')
def num(v):
    v=round(v,1);return str(int(v)) if v==int(v) else str(v)
def entry(ch,adv,d,b):
    return f'  {ch!r}: [{num(adv)}, [{", ".join(num(v) for v in b)}], "{d}"],'.replace("'",'"',2)

def face(G):
    rows=[]
    for ch,(l,W,r,p) in G.items():
        f=Fmt(lambda q:(q[0]+l,q[1]));p.draw(f);b=p.bounds
        rows.append(entry(ch,l+W+r,''.join(f.o),(b[0]+l,b[1],b[2]+l,b[3])))
    return '\n'.join(rows)

def serif(spec):
    rows=[];ver={}
    for ch,fam,file in spec:
        t=TTFont(FONTS/f'node_modules/@fontsource/{fam}/files/{fam}-{file}.woff2')
        gs=t.getGlyphSet();g=t.getBestCmap()[ord(ch)];k=100/t['head'].unitsPerEm
        p=pathops.Path();gs[g].draw(p.getPen(glyphSet=gs));p.simplify(fix_winding=True)
        f=Fmt(lambda q:(q[0]*k,-q[1]*k));p.draw(f);b=p.bounds
        rows.append(entry(ch,gs[g].width*k,''.join(f.o),(b[0]*k,-b[3]*k,b[2]*k,-b[1]*k)))
        ver[fam]=t['name'].getDebugName(5)
    return '\n'.join(rows),ver

reg=rune(16.4);bold=rune(18.2)
REG=set('ABCDEFGHILMNOPRSTUVXabcdegilnorst0123456789#%+−÷()/\U0001d451');BOLD=set('ACDEGLMNOPST+')
BRAND=set('fx-580VNX')
use=lambda g,s:{k:v for k,v in g.items() if k in s}
SER=[(c,'crimson-pro','latin-600-italic') for c in 'xyzie!']+[('π','stix-two-text','greek-600-italic'),('Σ','stix-two-text','greek-500-normal'),('Π','stix-two-text','greek-500-normal')]
srows,ver=serif(SER)
sb=face(use(bold,BOLD|BRAND))
OUT.write_text(f'''/**
 * Rune Armor lettering outlines. GENERATED by tools/rune-armor-glyphs/bake.py, do not edit.
 *
 * Format: char -> [advance, [x0, y0, x1, y1], path]. Units: y points down, baseline at y = 0.
 *
 * RUNE / RUNE_BOLD - original monoline techno lettering drawn for this faceplate after the
 *   approved artwork (cap height 100, x-height 75). Not derived from any existing font.
 *
 * SERIF - subset of two open fonts (em = 100), both under the SIL Open Font License, Version 1.1
 *   (https://openfontlicense.org); rounded, converted to SVG paths and still under that licence:
 *   - x y z i e !  Crimson Pro SemiBold Italic ({ver['crimson-pro']}), npm @fontsource/crimson-pro 6.0.3.
 *     Copyright 2018 The Crimson Pro Project Authors (https://github.com/Fonthausen/CrimsonPro)
 *   - π Σ Π  STIX Two Text ({ver['stix-two-text']}), npm @fontsource/stix-two-text 6.0.2.
 *     Copyright 2001-2021 The STIX Fonts Project Authors (https://github.com/stipub/stixfonts), with
 *     Reserved Font Name "TM Math". STIX Fonts(TM) is a trademark of The Institute of Electrical and
 *     Electronics Engineers, Inc.
 */

export const RUNE = Object.freeze({{
{face(use(reg,REG))}
}});

export const RUNE_BOLD = Object.freeze({{
{sb}
}});

export const SERIF = Object.freeze({{
{srows}
}});
''')
print(OUT.stat().st_size,ver)
