# Builds Bugsy's SVG. Used for the app, the icon and previews.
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
}
FX = '''<g class="fx fx-z"><text class="z z1" x="86" y="44" font-size="11">z</text><text class="z z2" x="94" y="34" font-size="13">z</text><text class="z z3" x="103" y="22" font-size="15">Z</text></g>
<g class="fx fx-sweat"><path class="drop" d="M90,46 q4.5,6.5 0,9.5 q-4.5,-3 0,-9.5Z" fill="#7CC6F2" stroke="#3F8CBF" stroke-width="0.8"/><path class="drop d2" d="M30,52 q3.5,5 0,7.5 q-3.5,-2.5 0,-7.5Z" fill="#7CC6F2" stroke="#3F8CBF" stroke-width="0.8"/></g>
<g class="fx fx-stars"><g class="orbit"><path d="M60,20 l2,4 l4.5,0.6 l-3.3,3 l0.9,4.4 l-4.1,-2.2 l-4.1,2.2 l0.9,-4.4 l-3.3,-3 l4.5,-0.6z" fill="#F6C744"/><path d="M84,30 l1.4,2.8 l3.1,0.4 l-2.3,2.1 l0.6,3 l-2.8,-1.5 l-2.8,1.5 l0.6,-3 l-2.3,-2.1 l3.1,-0.4z" fill="#F6C744"/><path d="M36,30 l1.4,2.8 l3.1,0.4 l-2.3,2.1 l0.6,3 l-2.8,-1.5 l-2.8,1.5 l0.6,-3 l-2.3,-2.1 l3.1,-0.4z" fill="#F6C744"/></g></g>'''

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
{acc_groups(["scarf"])}
<g class="face">{eye_groups()}{mouth_groups()}</g>
{acc_groups(["glasses","headlamp","hardhat","crown","sign"])}
</g>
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
