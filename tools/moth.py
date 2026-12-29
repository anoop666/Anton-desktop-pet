# Builds Anton's SVG. Used for the app, the icon and previews.
BODY="M92.8,77.1 Q97.1,83.9 89.7,87.5 Q91.3,95.3 83.0,96.2 Q81.7,104.2 73.6,102.3 Q69.5,109.4 62.5,104.9 Q56.2,110.3 51.1,103.8 Q43.3,106.9 40.7,99.2 Q32.4,99.5 32.7,91.5 Q24.9,89.0 28.0,81.6 Q21.6,76.7 27.2,70.9 Q22.9,64.1 30.3,60.5 Q28.7,52.7 37.0,51.8 Q38.3,43.8 46.4,45.7 Q50.5,38.6 57.5,43.1 Q63.8,37.7 68.9,44.2 Q76.7,41.1 79.3,48.8 Q87.6,48.5 87.3,56.5 Q95.1,59.0 92.0,66.4 Q98.4,71.3 92.8,77.1Z"
RUFF="M78.2,95.5 Q78.4,100.9 71.4,101.6 Q67.3,106.7 60.3,104.0 Q53.4,106.8 49.1,101.8 Q42.0,101.3 42.0,95.9 Q37.5,92.2 41.8,88.5 Q41.6,83.1 48.6,82.4 Q52.7,77.3 59.7,80.0 Q66.6,77.2 70.9,82.2 Q78.0,82.7 78.0,88.1 Q82.5,91.8 78.2,95.5Z"
TUFT="M66.0,44.0 Q67.8,47.5 63.0,47.5 Q60.0,51.0 57.0,47.5 Q52.2,47.5 54.0,44.0 Q52.2,40.5 57.0,40.5 Q60.0,37.0 63.0,40.5 Q67.8,40.5 66.0,44.0Z"

INK="#2B2540"
WING='''<path d="M39,63 C32,47 17,31 5,35 C-1,46 5,63 19,70 C27,74 34,71 39,68 Z" fill="#B3A6CC" stroke="#7D7196" stroke-width="1.6" stroke-linejoin="round"/>
<path d="M38,74 C29,73 15,79 14,90 C18,97 31,93 38,82 Z" fill="#A497BF" stroke="#7D7196" stroke-width="1.5" stroke-linejoin="round"/>
<path d="M20,44 q-3.5,0 -3.5,3.5 v4 q0,2.4 -2.6,2.9 q2.6,0.5 2.6,2.9 v4 q0,3.5 3.5,3.5" fill="none" stroke="#6E6388" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>
<circle cx="26" cy="85" r="2.6" fill="#7D7196"/>'''
ANT='''<path d="M54,46 Q49,32 41,23" fill="none" stroke="#5E5476" stroke-width="2" stroke-linecap="round"/>
<path d="M41,23 C33,20 30,10 36,6 C41,9 45,17 41,23 Z" fill="#8E83A3" stroke="#5E5476" stroke-width="1.3"/>
<path d="M41,22 L37,9 M39,17 L35,15 M40,13 L38,11 M40,18 L43,15 M39,13 L41,10" stroke="#5E5476" stroke-width="0.9" stroke-linecap="round"/>'''

def eye_pair(inner):
    return inner(48) + inner(72)

EYES = {
 "open": eye_pair(lambda x: f'<g class="eye"><circle cx="{x}" cy="68" r="8.2" fill="{INK}"/><circle cx="{x+2.6}" cy="65" r="2.8" fill="#fff"/><circle cx="{x-2.4}" cy="71" r="1.3" fill="#fff"/></g>'),
 "sparkle": eye_pair(lambda x: f'<circle cx="{x}" cy="68" r="8.8" fill="{INK}"/><circle cx="{x+2.4}" cy="64.6" r="3.4" fill="#fff"/><circle cx="{x-2.6}" cy="71.2" r="1.8" fill="#fff"/><path d="M{x+4.5},69 l1,2 l2,1 l-2,1 l-1,2 l-1,-2 l-2,-1 l2,-1z" fill="#FFE58A"/>'),
 "closed": eye_pair(lambda x: f'<path d="M{x-7},68 Q{x},74 {x+7},68" fill="none" stroke="{INK}" stroke-width="2.4" stroke-linecap="round"/>'),
 "happy": eye_pair(lambda x: f'<path d="M{x-7},71 Q{x},61 {x+7},71" fill="none" stroke="{INK}" stroke-width="2.6" stroke-linecap="round"/>'),
 "x": eye_pair(lambda x: f'<path d="M{x-5},63 L{x+5},73 M{x+5},63 L{x-5},73" stroke="{INK}" stroke-width="2.6" stroke-linecap="round"/>'),
 "tired": eye_pair(lambda x: f'<circle cx="{x}" cy="69" r="7.4" fill="{INK}"/><circle cx="{x+2.2}" cy="70.5" r="1.6" fill="#fff"/><path d="M{x-8.6},69.2 A8.6,8.6 0 0 1 {x+8.6},69.2 Z" fill="#D9D0E4"/><path d="M{x-8},69.2 L{x+8},69.2" stroke="{INK}" stroke-width="2" stroke-linecap="round"/>'),
 "wide": eye_pair(lambda x: f'<circle cx="{x}" cy="68" r="8.6" fill="#fff" stroke="{INK}" stroke-width="2"/><circle cx="{x+1}" cy="68" r="3.2" fill="{INK}"/>'),
 "dizzy": eye_pair(lambda x: f'<g class="spin" style="transform-origin:{x}px 68px"><path d="M{x},68 m-1,0 a1,1 0 1,1 2,0 a2.6,2.6 0 1,1 -5.2,0 a4.2,4.2 0 1,1 8.4,0 a5.8,5.8 0 1,1 -11.6,0" fill="none" stroke="{INK}" stroke-width="1.8" stroke-linecap="round"/></g>'),
}
MOUTHS = {
 "smile": f'<path d="M55.5,81 Q60,85.5 64.5,81" fill="none" stroke="{INK}" stroke-width="2" stroke-linecap="round"/>',
 "open": f'<ellipse cx="60" cy="83" rx="3" ry="3.6" fill="{INK}"/><ellipse cx="60" cy="85" rx="1.9" ry="1.3" fill="#F08FA4"/>',
 "grin": f'<path d="M53,80 Q60,91 67,80 Z" fill="{INK}" stroke="{INK}" stroke-width="1.5" stroke-linejoin="round"/><path d="M56.5,85.5 Q60,88.5 63.5,85.5 Q60,83.5 56.5,85.5Z" fill="#F08FA4"/>',
 "wavy": f'<path d="M53,83 q1.75,-2 3.5,0 t3.5,0 t3.5,0 t3.5,0" fill="none" stroke="{INK}" stroke-width="1.8" stroke-linecap="round"/>',
 "flat": f'<path d="M56,83 H64" stroke="{INK}" stroke-width="2" stroke-linecap="round"/>',
 "tongue": f'<path d="M55,81 Q60,85 65,81" fill="none" stroke="{INK}" stroke-width="2" stroke-linecap="round"/><path d="M60,82.6 q0,6 3,6 q3,0 2.4,-6.2" fill="#F08FA4" stroke="{INK}" stroke-width="1.2"/>',
}
ACC = {
 "scarf": '''<path d="M31,87 Q60,99 89,87 L88.5,94 Q60,106 31.5,94 Z" fill="#E0603F" stroke="#A8401F" stroke-width="1.2"/>
<path d="M40,91.2 L42,97.5 M52,94 L53,100.5 M64,94.3 L63.5,100.6 M76,91.6 L74.6,98" stroke="#F3C34A" stroke-width="3"/>
<path d="M76,93 L83,107 L77,108.5 L71.5,95.5 Z" fill="#E0603F" stroke="#A8401F" stroke-width="1.2"/>''',
 "headlamp": '''<path d="M34,54 Q60,44 86,54 L86,58.5 Q60,48.5 34,58.5 Z" fill="#3A3450"/>
<circle class="lamp-glow" cx="60" cy="48" r="10" fill="#FFE58A" opacity="0.35"/>
<circle cx="60" cy="48" r="5.2" fill="#FFE58A" stroke="#C9A23A" stroke-width="1.6"/>''',
 "glasses": f'''<circle cx="48" cy="68" r="11" fill="#ffffff" fill-opacity="0.12" stroke="{INK}" stroke-width="1.9"/>
<circle cx="72" cy="68" r="11" fill="#ffffff" fill-opacity="0.12" stroke="{INK}" stroke-width="1.9"/>
<path d="M57.5,66 Q60,63.5 62.5,66" fill="none" stroke="{INK}" stroke-width="1.9"/>''',
 "crown": '''<g transform="rotate(-12 60 34)"><path d="M49,41 L50.5,27 L56,34 L60,24 L64,34 L69.5,27 L71,41 Z" fill="#F6C744" stroke="#B8891E" stroke-width="1.4" stroke-linejoin="round"/>
<circle cx="60" cy="36.5" r="1.9" fill="#E0603F"/><circle cx="53.5" cy="38" r="1.3" fill="#6FB3E0"/><circle cx="66.5" cy="38" r="1.3" fill="#6FB3E0"/></g>''',
 "sign": f'''<g class="sign-wave"><path d="M86,92 L99,30" stroke="#8A5A2B" stroke-width="3.2" stroke-linecap="round"/>
<g transform="rotate(8 99 18)"><rect x="76" y="5" width="46" height="24" rx="4" fill="#F3D9A4" stroke="#A8743A" stroke-width="1.8"/>
<text x="99" y="21.5" text-anchor="middle" font-family="Segoe UI, Arial, sans-serif" font-size="10.5" font-weight="800" fill="{INK}">BREAK?</text></g></g>''',
 "hardhat": '''<path d="M38,52 Q38,30 60,30 Q82,30 82,52 Z" fill="#F2B51D" stroke="#B37F0B" stroke-width="1.5"/>
<path d="M60,30 V51" stroke="#B37F0B" stroke-width="2.2"/>
<rect x="32" y="50" width="56" height="5.5" rx="2.7" fill="#F2B51D" stroke="#B37F0B" stroke-width="1.4"/>''',
 "beanie": '''<path d="M36,52 Q36,28 60,28 Q84,28 84,52 Z" fill="#E0603F" stroke="#A8401F" stroke-width="1.4"/>
<path d="M46,32 V50 M54,29 V50 M66,29 V50 M74,32 V50" stroke="#C24A2C" stroke-width="1.4"/>
<rect x="33" y="47" width="54" height="8" rx="4" fill="#F3C34A" stroke="#B8891E" stroke-width="1.3"/>
<circle cx="60" cy="25" r="6" fill="#F5EFE6" stroke="#CBBFA8" stroke-width="1.2"/>''',
 "partyhat": '''<g transform="rotate(12 60 46)"><path d="M49,48 L60,14 L71,48 Z" fill="#B9AECF" stroke="#7D7196" stroke-width="1.4" stroke-linejoin="round"/>
<path d="M56.5,25 L63.5,25 M53.5,34 L66.5,34 M51,42.5 L69,42.5" stroke="#F5C451" stroke-width="3"/>
<circle cx="60" cy="13" r="4" fill="#E8A0B4" stroke="#B0607A" stroke-width="1"/></g>''',
 "santahat": '''<path d="M38,50 C40,28 62,16 80,26 C88,30 92,38 94,45 L86,47 C84,41 80,37 76,37 C80,42 82,46 82,50 Z" fill="#D9363E" stroke="#9E1F27" stroke-width="1.4" stroke-linejoin="round"/>
<rect x="34" y="46" width="52" height="9" rx="4.5" fill="#F5EFE6" stroke="#CBBFA8" stroke-width="1.2"/>
<circle cx="92" cy="48" r="5.5" fill="#F5EFE6" stroke="#CBBFA8" stroke-width="1.2"/>''',
 "sunglasses": f'''<rect x="36.5" y="61" width="23" height="14" rx="5" fill="#1E1B2E" stroke="{INK}" stroke-width="1.6"/>
<rect x="60.5" y="61" width="23" height="14" rx="5" fill="#1E1B2E" stroke="{INK}" stroke-width="1.6"/>
<path d="M59.5,65 H60.5" stroke="{INK}" stroke-width="2"/><path d="M40,64.5 L46,64.5 M64,64.5 L70,64.5" stroke="#fff" stroke-opacity="0.6" stroke-width="1.6" stroke-linecap="round"/>''',
 "garland": '''<g stroke="#5E5476" stroke-width="0.8">''' + "".join(f'<circle cx="{34+i*6.5:.1f}" cy="{88+ (1-abs(i-4)/4)*7:.1f}" r="3.6" fill="{["#F6C744","#E0603F"][i%2]}"/>' for i in range(9)) + "</g>",
 "colors": '''<g opacity="0.75"><circle cx="40" cy="60" r="4.5" fill="#E860A0"/><circle cx="80" cy="57" r="3.5" fill="#7BC47F"/><circle cx="46" cy="93" r="5" fill="#6FB3E0"/><circle cx="78" cy="92" r="4" fill="#F6C744"/><circle cx="62" cy="52" r="3" fill="#B978E6"/></g>''',
 "umbrella": '''<g class="umbrella"><path d="M88,30 L96,100 q1,5 -4,5" fill="none" stroke="#5E5476" stroke-width="2.4" stroke-linecap="round"/>
<path d="M58,32 Q88,-6 118,32 Q110.5,26 103,32 Q95.5,26 88,32 Q80.5,26 73,32 Q65.5,26 58,32 Z" fill="#6FB3E0" stroke="#3F8CBF" stroke-width="1.4" stroke-linejoin="round"/>
<path d="M88,13 Q84,22 88,32 Q92,22 88,13" fill="#F6C744"/></g>''',
 "cup": '''<g><path d="M86,84 L100,84 L98,104 L88,104 Z" fill="#DFF1FB" stroke="#3F8CBF" stroke-width="1.4" stroke-linejoin="round"/>
<path d="M87.2,92 L98.8,92 L98,104 L88,104 Z" fill="#7CC6F2"/><path d="M96,76 L93,96" stroke="#E0603F" stroke-width="2" stroke-linecap="round"/></g>''',
 "photo": f'''<g transform="rotate(10 98 82)"><rect x="84" y="64" width="30" height="34" rx="2" fill="#fff" stroke="{INK}" stroke-width="1.5"/>
<rect x="87" y="67" width="24" height="21" fill="#6FB3E0"/><path d="M87,88 L95,77 L100,84 L104,80 L111,88 Z" fill="#7BC47F"/><circle cx="106" cy="72" r="2.6" fill="#F6C744"/></g>''',
 "note": '''<g transform="rotate(-8 96 82)"><rect x="84" y="66" width="26" height="30" rx="2" fill="#FFF4B8" stroke="#C9A23A" stroke-width="1.4"/>
<path d="M88,74 H106 M88,80 H106 M88,86 H100" stroke="#A08A3C" stroke-width="1.3" stroke-linecap="round"/></g>''',
 "diya": '''<g><circle class="lamp-glow" cx="96" cy="88" r="9" fill="#FFE58A" opacity="0.35"/><path d="M84,96 Q96,110 108,96 Z" fill="#C8742E" stroke="#7E4416" stroke-width="1.3" stroke-linejoin="round"/>
<path d="M96,80 Q101,88 96,93 Q91,88 96,80Z" fill="#FFB347"/><path d="M96,85 Q98.5,89 96,92 Q93.5,89 96,85Z" fill="#FFE58A"/></g>''',
 "lantern": '''<g><path d="M86,96 L96,56" stroke="#8A5A2B" stroke-width="2.4" stroke-linecap="round"/><path d="M96,56 v4" stroke="#5E5476" stroke-width="1.4"/>
<path d="M96,58 L103,65 L89,65 Z" fill="#B8891E"/><rect x="89" y="65" width="14" height="19" rx="2" fill="#F6C744" stroke="#B8891E" stroke-width="1.3"/>
<ellipse class="lamp-glow" cx="96" cy="74.5" rx="3.6" ry="5.5" fill="#FFF3B0"/><path d="M89,84 L103,84 L96,91 Z" fill="#B8891E"/></g>''',
 "timer": '''<g class="timer"><circle cx="24" cy="98" r="10" fill="#E0603F" stroke="#A8401F" stroke-width="1.4"/>
<path d="M24,88.5 L20.5,84.5 L24,86.5 L27.5,84.5 Z" fill="#7BC47F" stroke="#4E8B52" stroke-width="0.8"/>
<path class="timer-hand" d="M24,98 L24,92" stroke="#fff" stroke-width="1.8" stroke-linecap="round"/><path d="M24,98 L28,98" stroke="#fff" stroke-width="1.8" stroke-linecap="round"/></g>''',
}
FX = '''<g class="fx fx-z"><text class="z z1" x="86" y="44" font-size="11">z</text><text class="z z2" x="94" y="34" font-size="13">z</text><text class="z z3" x="103" y="22" font-size="15">Z</text></g>
<g class="fx fx-sweat"><path class="drop" d="M90,46 q4.5,6.5 0,9.5 q-4.5,-3 0,-9.5Z" fill="#7CC6F2" stroke="#3F8CBF" stroke-width="0.8"/><path class="drop d2" d="M30,52 q3.5,5 0,7.5 q-3.5,-2.5 0,-7.5Z" fill="#7CC6F2" stroke="#3F8CBF" stroke-width="0.8"/></g>
<g class="fx fx-stars"><g class="orbit"><path d="M60,20 l2,4 l4.5,0.6 l-3.3,3 l0.9,4.4 l-4.1,-2.2 l-4.1,2.2 l0.9,-4.4 l-3.3,-3 l4.5,-0.6z" fill="#F6C744"/><path d="M84,30 l1.4,2.8 l3.1,0.4 l-2.3,2.1 l0.6,3 l-2.8,-1.5 l-2.8,1.5 l0.6,-3 l-2.3,-2.1 l3.1,-0.4z" fill="#F6C744"/><path d="M36,30 l1.4,2.8 l3.1,0.4 l-2.3,2.1 l0.6,3 l-2.8,-1.5 l-2.8,1.5 l0.6,-3 l-2.3,-2.1 l3.1,-0.4z" fill="#F6C744"/></g></g>'''

FX += '''<g class="fx fx-notes"><text class="note n1" x="28" y="44" font-size="14">\u266A</text><text class="note n2" x="88" y="36" font-size="16">\u266B</text><text class="note n3" x="58" y="22" font-size="12">\u266A</text></g>
<g class="fx fx-rain">''' + "".join(f'<path class="rain r{i%3}" d="M{8+i*15},{-6+(i*23)%30} l-2,7" stroke="#5AA7E0" stroke-width="1.5" stroke-linecap="round"/>' for i in range(8)) + '''</g>
<g class="fx fx-snow">''' + "".join(f'<text class="flake f{i%3}" x="{14+i*24}" y="{4+(i*17)%20}" font-size="9">\u2744</text>' for i in range(5)) + '''</g>
<g class="fx fx-wind"><path class="gust g1" d="M96,46 q10,-3 22,0" fill="none" stroke="#B3C1D6" stroke-width="1.6" stroke-linecap="round"/><path class="gust g2" d="M92,66 q12,-3 26,0" fill="none" stroke="#B3C1D6" stroke-width="1.6" stroke-linecap="round"/><path class="gust g3" d="M98,86 q9,-3 20,0" fill="none" stroke="#B3C1D6" stroke-width="1.6" stroke-linecap="round"/></g>'''

def svg(eyes=None, mouth=None, acc=(), static=False, fx=True, extra_attrs=''):
    def eye_groups():
        if static:
            return f'<g>{EYES[eyes]}</g>'
        return ''.join(f'<g class="eyes eyes-{k}">{v}</g>' for k,v in EYES.items())
    def mouth_groups():
        if static:
            return f'<g>{MOUTHS[mouth]}</g>'
        return ''.join(f'<g class="mouth mouth-{k}">{v}</g>' for k,v in MOUTHS.items())
    def acc_groups(names):
        if static:
            return ''.join(f'<g>{ACC[a]}</g>' for a in acc if a in names)
        return ''.join(f'<g class="acc acc-{a}">{ACC[a]}</g>' for a in names)
    return f'''<svg {extra_attrs} viewBox="0 0 120 120" xmlns="http://www.w3.org/2000/svg">
<ellipse class="shadow" cx="60" cy="117" rx="27" ry="3.6" fill="#000" opacity="0.18"/>
<g class="flip"><g class="whole">
<g class="wing wing-l">{WING}</g>
<g class="wing wing-r"><g transform="translate(120,0) scale(-1,1)">{WING}</g></g>
<g class="ant ant-l">{ANT}</g>
<g class="ant ant-r"><g transform="translate(120,0) scale(-1,1)">{ANT}</g></g>
<g class="legs"><rect class="leg l1" x="43" y="102" width="5.5" height="14.5" rx="2.75" fill="#5E5476"/><rect class="leg l2" x="52.5" y="103" width="5.5" height="14" rx="2.75" fill="#5E5476"/><rect class="leg l3" x="62" y="103" width="5.5" height="14" rx="2.75" fill="#5E5476"/><rect class="leg l4" x="71.5" y="102" width="5.5" height="14.5" rx="2.75" fill="#5E5476"/></g>
<g class="torso">
<path d="{BODY}" fill="#D9D0E4" stroke="#8E83A3" stroke-width="1.8" stroke-linejoin="round"/>
<path d="{RUFF}" fill="#F5EFE6" stroke="#CBBFA8" stroke-width="1.2" stroke-linejoin="round"/>
<path d="{TUFT}" fill="#D9D0E4" stroke="#8E83A3" stroke-width="1.4" stroke-linejoin="round" transform="rotate(-18 60 44) translate(-1,-1)"/>
<ellipse cx="39.5" cy="79" rx="5" ry="3" fill="#F2A7B8" opacity="0.75"/><ellipse cx="80.5" cy="79" rx="5" ry="3" fill="#F2A7B8" opacity="0.75"/>
{acc_groups(["scarf","garland","colors"])}
<g class="face">{eye_groups()}{mouth_groups()}</g>
{acc_groups(["glasses","sunglasses","headlamp","hardhat","crown","beanie","santahat","partyhat","sign","cup","photo","note","diya","lantern","timer"])}
</g>
{acc_groups(["umbrella"])}
</g></g>
{FX if fx else ''}
</svg>'''

if __name__ == "__main__":
    import sys, os
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    poses = [("idle","open","smile",()),("happy","happy","grin",("scarf",)),("sleep","closed","flat",()),("tired","tired","wavy",("headlamp","scarf")),
             ("chase","sparkle","open",()),("faint","x","tongue",()),("held","wide","open",("glasses","scarf")),("dizzy","dizzy","wavy",()),
             ("supervise","open","flat",("hardhat",)),("sign","happy","smile",("sign",)),("legend","happy","grin",("scarf","headlamp","glasses","crown"))]
    for name,e,m,a in poses:
        open(f"{out}/{name}.svg","w").write(svg(e,m,a,static=True,fx=False))
