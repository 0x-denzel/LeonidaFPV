// LarpFPV's overlay: Betaflight's OSD (drawn with Betaflight's own font) or a simple one, the
// drone's front props at the edges of the picture, and the F8 options menu. The game advances and
// draws this movie every frame by itself; the mod calls the root's fpv_* functions when
// something changes.
//
// The game shows the movie unscaled in a viewport the size of its UI (not 1920x1080), so
// everything is laid out from the stage's real size, again whenever it changes.
//
// Build: ../../tools/build-movie.ps1 (Haxe 4.3). AS3. Fonts: DejaVu Sans Bold (DejaVu-LICENSE)
// and Betaflight's OSD font, bfont.bin from betaflight-default.mcm (GPL-3.0, BFONT-README.md).
// Structure after Z-ROX's menu movie (GPL-3.0-or-later).

import flash.display.GradientType;
import flash.display.Graphics;
import flash.display.Shape;
import flash.display.Sprite;
import flash.display.StageAlign;
import flash.display.StageScaleMode;
import flash.events.Event;
import flash.filters.GlowFilter;
import flash.geom.Matrix;
import flash.text.Font;
import flash.text.TextField;
import flash.text.TextFormat;
import flash.text.TextFormatAlign;

@:font("DejaVuSans-Bold.ttf", " -~°")
class OsdFont extends Font {}

class Overlay extends Sprite {
	static inline var COLS = 30;
	static inline var CELLS = 16 * 30;

	var font:String;
	var w = 0.0;
	var h = 0.0;
	var digital = false;
	var wide = false;

	// The simple OSD.
	var volts:TextField;
	var speed:TextField;
	var alt:TextField;
	var osdOn = false;

	// DJI Goggles 3 / O4 OSD.
	var dji:DjiOsd;
	var djiOn = false;

	// Antigravity A1 Vision Goggles OSD.
	var a1:AntigravityOsd;
	var a1On = false;

	// Betaflight's OSD.
	var bfont:Array<Int> = [];
	var grid:Sprite;
	var cells:Array<Shape> = [];
	var codes:Array<Int> = [];
	var rows = 16;
	var gridOn = false;

	// Props: the drone's own props, motors, arms (or ducts) where the camera really sees them.
	// Camera space: x right, y up, z forward, metres (fpvhost.c publish_props).
	var props:Shape;
	var propsOn = false;
	var pTan = 1.0;
	var pR = 0.065;
	var pBlades = 3;
	var pDucted = false;
	// Optional native guard section, in metres from the propeller plane.
	var rimOuter = 0.0;
	var rimInner = 0.0;
	var rimTop = 0.0;
	var rimDepth = 0.0;
	var pBroken = 0;
	var pAx:Array<Float> = [1, 0, 0, 0, 0, 1, 0, 1, 0]; // the drone's right, forward, up
	var pC:Array<Float> = [0, 0, 0];
	var pHub:Array<Float> = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
	var cFirst = true;
	var cX = 0.0;
	var cY = 0.0;
	var pRpm:Array<Float> = [0, 0, 0, 0];
	var pDir:Array<Float> = [1, -1, -1, 1];
	var pPhase:Array<Float> = [0.0, 0.0, 0.0, 0.0];
	var pPosed = false;
	var propErr = "";
	public var diag = "";
	var pLast = -1;
	var poly:Array<Float> = [];

	// The analog video look: 4:3 picture, scan lines, snow.
	var fx:Sprite;
	var lines:Shape;
	var snow:Shape;
	var videoOn = false;
	var noise = 0.0;
	// libfpv's analog field, 5 bytes a line (fpvhost.c publish_signal); empty: no signal data
	var sig:Array<Int> = [];
	var sigCount = 0;
	var sigPic = 0;
	var sigRoll = 0.0;
	var fieldParity = 0;
	var veil:Shape;

	// Live FPV stick overlay ([+] [+] Throttle/Yaw + Pitch/Roll boxes across all OSD modes)
	var sticks:Shape;
	var sticksOn:Bool = false;
	var stAx:Array<Float> = [0.0, 0.0, -1.0, 0.0];
	// Framing lines below every OSD: bit 0 3x3, bit 1 diagonals
	var guides:Shape;
	var guideLines = 0;
	// Center FPV aiming crosshair across all OSD modes
	var crosshair:Shape;
	var crosshairOn:Bool = false;

	// Direction Radar, In-View Player Marker & RTH badge
	var navSprite:Sprite;
	var navGfx:Shape;
	var navTicksTf:Array<TextField> = [];
	var navHomeTf:TextField;
	var navWpTf:TextField;
	var navPmTf:TextField;
	var navRthTf:TextField;
	var navOn:Bool = false;
	var navRadarOn:Bool = false;
	var navTopBar:Bool = false;
	var navHdg:Float = 0.0;
	var navHomeDeg:Float = 0.0;
	var navHomeDist:Float = 0.0;
	var navWpOn:Bool = false;
	var navWpDeg:Float = 0.0;
	var navWpDist:Float = 0.0;
	var navPmMode:Int = 0;
	var navPmU:Float = 0.5;
	var navPmV:Float = 0.5;
	var navPmDist:Float = 0.0;
	var navRth:Int = 0;

	// Trick combo HUD (Rust tricks.rs Combo::payload; design/combo-system.md)
	var trickSprite:Sprite;
	var trickGfx:Shape;
	var trickComboTf:TextField;
	var trickMultTf:TextField;
	var trickChainTf:TextField;
	var trickScoreTf:TextField;
	var trickNewTf:TextField;
	var trickSessionTf:TextField;
	var trickOn:Bool = false;
	var trickPhase:Int = 0; // 0 idle, 1 live, 2 bank, 3 bail
	var trickMult:Int = 0;
	var trickScore:Int = 0;
	var trickTimer:Int = 0;
	var trickChain:String = "";
	var trickNewest:String = "";
	var trickFlash:Int = 0;
	var trickSession:Int = 0;
	var trickBest:Int = 0;
	var trickShow:Int = 0;
	var trickSessionAlpha:Int = 0;
	var trickOlder:Int = 0;
	var trickUrl:String = "";
	var trickTop:Shape;
	var trickPieces:Array<ComboPiece> = [];
	var pBannerDim:ComboPiece;
	var pBanner:ComboPiece;
	var pCombo:ComboPiece;
	var pMult:ComboPiece;
	var pTag:ComboPiece;
	var pBadge:ComboPiece;
	var pBrush:ComboPiece;
	var pCracked:ComboPiece;
	var pBailed:ComboPiece;
	var pList:Array<ComboPiece> = [];
	var trickListTf:Array<TextField> = [];
	var fViceBold:String;
	var fViceBody:String;
	/** Saira ExtraBold Italic: the combo HUD's text leans with its slanted art. */
	var fViceItalic:String;

	// The menu.
	var menuPanel:MenuPanel;
	var menuOn = false;
	var menuPayload = "";
	var menuSel = -1;
	var menuFooter = "";
	var notice:TextField;
	var noticePill:Shape;
	var noticeCustom = false;

	public function new() {
		super();
		Font.registerFont(OsdFont);
		font = new OsdFont().fontName;
		var hex = BFontData.HEX;
		var i = 0;
		while (i + 1 < hex.length) {
			bfont.push(hexDigit(hex.charCodeAt(i)) * 16 + hexDigit(hex.charCodeAt(i + 1)));
			i += 2;
		}
		props = new Shape();
		addChild(props);
		fx = new Sprite();
		addChild(fx);
		veil = new Shape();
		fx.addChild(veil);
		snow = new Shape();
		fx.addChild(snow);
		lines = new Shape();
		fx.addChild(lines);
		addEventListener(Event.ENTER_FRAME, onFrame);
		guides = new Shape();
		addChild(guides);
		grid = new Sprite();
		addChild(grid);
		for (i in 0...CELLS) {
			var s = new Shape();
			grid.addChild(s);
			cells.push(s);
			codes.push(0x20);
		}
		dji = new DjiOsd();
		addChild(dji);
		var fns = dji.fontNames();
		fViceBold = fns[0];
		fViceBody = fns[1];
		fViceItalic = fns[2];
		a1 = new AntigravityOsd(fViceBody);
		addChild(a1);
		volts = field(this);
		speed = field(this);
		alt = field(this);
		sticks = new Shape();
		addChild(sticks);
		crosshair = new Shape();
		addChild(crosshair);
		navSprite = new Sprite();
		addChild(navSprite);
		navGfx = new Shape();
		navSprite.addChild(navGfx);
		for (_ in 0...9) navTicksTf.push(field(navSprite));
		navHomeTf = field(navSprite);
		navWpTf = field(navSprite);
		navPmTf = field(navSprite);
		navRthTf = field(navSprite);
		trickSprite = new Sprite();
		addChild(trickSprite);
		trickGfx = new Shape();
		trickSprite.addChild(trickGfx);
		// Art pieces above the fallback shapes, text above the art, the strike line on top.
		pBannerDim = piece();
		pBanner = piece();
		pBadge = piece();
		pCombo = piece();
		pMult = piece();
		pTag = piece();
		pBrush = piece();
		pCracked = piece();
		pBailed = piece();
		for (_ in 0...4) pList.push(piece());
		trickComboTf = field(trickSprite);
		trickMultTf = field(trickSprite);
		trickChainTf = field(trickSprite);
		trickScoreTf = field(trickSprite);
		trickNewTf = field(trickSprite);
		trickSessionTf = field(trickSprite);
		for (_ in 0...4) trickListTf.push(field(trickSprite));
		trickTop = new Shape();
		trickSprite.addChild(trickTop);
		noticePill = new Shape();
		addChild(noticePill);
		notice = field(this);
		notice.text = 'Please switch to a 5" and the Air65 or Meteor75 for tracked LOS';
		notice.visible = false;
		menuPanel = new MenuPanel(fns[0], fns[1], font);
		addChild(menuPanel);
		apply();
	}

	static function hexDigit(c:Int):Int {
		return c >= 97 ? c - 87 : (c >= 65 ? c - 55 : c - 48);
	}

	function field(parent:Sprite):TextField {
		var t = new TextField();
		t.embedFonts = true;
		t.selectable = false;
		parent.addChild(t);
		return t;
	}

	/** The screen size: the stage's, unless the player reports nothing sensible. */
	function measure():Bool {
		var nw:Float = 1920, nh:Float = 1080;
		var st = flash.Lib.current.stage;
		if (st != null && st.stageWidth > 100 && st.stageHeight > 100) {
			nw = st.stageWidth;
			nh = st.stageHeight;
		}
		if (nw == w && nh == h) return false;
		w = nw;
		h = nh;
		return true;
	}

	/** The OSD's area: 4:3 for analog goggles, 16:9 for digital, centred. */
	function osdBox():{x:Float, y:Float, w:Float, h:Float} {
		if (wide) {
			var bw = Math.min(w, h * 16 / 9);
			var bh = bw * 9 / 16;
			return {x: (w - bw) / 2, y: (h - bh) / 2, w: bw, h: bh};
		}
		var bw = Math.min(w, h * 4 / 3);
		return {x: (w - bw) / 2, y: 0.0, w: bw, h: h};
	}

	/** Betaflight's grid. Analog goggles set to 16:9 stretch the whole signal, characters included.
		Digital goggles draw the characters themselves: over a 16:9 picture the 30 columns keep their
		4:3 shape and sit in the middle, not stretched to a third wider. */
	function gridBox():{x:Float, y:Float, w:Float, h:Float} {
		var box = osdBox();
		if (!digital) return box;
		var gw = Math.min(box.w, box.h * 4 / 3);
		return {x: box.x + (box.w - gw) / 2, y: box.y, w: gw, h: box.h};
	}

	public function fpv_notice(on:Bool, ?msg:String):String {
		noticeCustom = (msg != null && msg != "");
		notice.text = noticeCustom ? msg : 'Please switch to a 5" and the Air65 or Meteor75 for tracked LOS';
		notice.visible = on;
		noticePill.visible = on && noticeCustom;
		measure();
		layout();
		return "ok";
	}

	function layout() {
		noticePill.graphics.clear();
		if (noticeCustom && notice.visible && w > 0) {
			var fsz = Std.int(Math.max(15, Math.round(Math.min(h * 0.024, w * 0.017))));
			var ny = sticksOn ? (h * 0.215) : (h * 0.145);
			place(notice, TextFormatAlign.CENTER, w * 0.1, ny, w * 0.8, fsz, true);
			var pillBg = 0xC81E24;
			if (notice.text == "ARMED") {
				pillBg = 0x104E2C;
			} else if (notice.text == "DISARMED") {
				pillBg = 0xA16207;
			} else if (~/^(Angle|Acro|Camera) mode/.match(notice.text)) {
				pillBg = 0x17242C;
			} else if (notice.text.indexOf("Ready") == 0 || notice.text.indexOf("Bind Arm") == 0) {
				pillBg = 0x17242C;
			} else if (notice.text.indexOf("Lower throttle") == 0 || notice.text.indexOf("Toggle arm") == 0) {
				pillBg = 0xB45309;
			}
			var pw = Math.min(w * 0.88, Math.max(120, notice.textWidth + 36));
			var ph = notice.textHeight + 14;
			var px = (w - pw) * 0.5;
			var py = ny - 5;
			noticePill.graphics.beginFill(pillBg, 0.92);
			noticePill.graphics.drawRoundRect(px, py, pw, ph, 8, 8);
			noticePill.graphics.endFill();
			noticePill.visible = true;
		} else {
			noticePill.visible = false;
			place(notice, TextFormatAlign.CENTER, w*0.05, h*0.26, w*0.9, Math.round(Math.min(h*0.031,w*0.023)), true);
		}
		var box = osdBox();
		var size = Math.round(h * 0.042);
		var left = box.x + box.w * 0.05;
		var right = box.x + box.w * 0.95;
		var y = box.y + box.h * 0.865;
		place(volts, TextFormatAlign.LEFT, left, y, box.w * 0.3, size, true);
		place(speed, TextFormatAlign.CENTER, w / 2 - box.w * 0.15, y, box.w * 0.3, size, true);
		place(alt, TextFormatAlign.RIGHT, right - box.w * 0.3, y, box.w * 0.3, size, true);
		if (dji != null) dji.setBox(box.x, box.y, box.w, box.h);
		if (a1 != null) a1.setBox(box.x, box.y, box.w, box.h);
		drawGuides();
		drawSticks();
		drawCrosshair();
		drawNav();
		drawTricks();
		layoutGrid();
		drawProps();
		drawLines();
		layoutMenu();
	}

	function place(t:TextField, align:TextFormatAlign, x:Float, y:Float, width:Float, size:Int, outline:Bool, color = 0xFFFFFF) {
		var keep = t.text;
		t.defaultTextFormat = new TextFormat(font, size, color, null, null, null, null, null, align);
		t.x = x;
		t.y = y;
		t.width = width;
		t.height = size * 1.5;
		t.filters = outline ? [new GlowFilter(0x000000, 1.0, 4, 4, 6, 1)] : [];
		t.text = keep;
	}

	// ---- Betaflight's OSD ----------------------------------------------------------------------

	function layoutGrid() {
		var box = gridBox();
		var cw = box.w / COLS, ch = box.h / rows;
		for (i in 0...CELLS) {
			var s = cells[i];
			var r = Std.int(i / COLS), c = i % COLS;
			s.x = box.x + c * cw;
			s.y = box.y + r * ch;
			s.visible = r < rows;
			drawCell(i);
		}
	}

	/** One character of Betaflight's font: 12 x 18 pixels, black outline then white. */
	function drawCell(i:Int) {
		var g = cells[i].graphics;
		g.clear();
		var code = codes[i];
		if (code == 0x20 || code == 0) return;
		var box = gridBox();
		var px = box.w / COLS / 12, py = box.h / rows / 18;
		var base = code * 54;
		for (pass in 0...2) {
			g.beginFill(pass == 0 ? 0x000000 : 0xFFFFFF, 1.0);
			for (row in 0...18) {
				var x0 = -1;
				for (col in 0...13) {
					var on = false;
					if (col < 12) {
						var b = bfont[base + row * 3 + (col >> 2)];
						var v = (b >> (6 - 2 * (col & 3))) & 3;
						on = pass == 0 ? v == 0 : v == 2;
					}
					if (on && x0 < 0) {
						x0 = col;
					} else if (!on && x0 >= 0) {
						g.drawRect(x0 * px, row * py, (col - x0) * px, py);
						x0 = -1;
					}
				}
			}
			g.endFill();
		}
	}

	public function fpv_grid(on:Bool, n:Int, hex:String):String {
		try {
			grid_(on, n, hex);
		} catch (e:Dynamic) {
			return "error: " + Std.string(e);
		}
		var shown = 0;
		for (c in codes) if (c != 0 && c != 0x20) shown++;
		return w + "x" + h + ", " + shown + " characters, font " + bfont.length;
	}

	function grid_(on:Bool, n:Int, hex:String) {
		var prevGrid = gridOn;
		gridOn = on;
		if (on) {
			var relayout = n != rows && n >= 1 && n <= 16;
			if (relayout) rows = n;
			for (i in 0...CELLS) {
				var code = i * 2 + 1 < hex.length ? hexDigit(hex.charCodeAt(i * 2)) * 16 + hexDigit(hex.charCodeAt(i * 2 + 1)) : 0x20;
				if (code != codes[i]) {
					codes[i] = code;
					if (!relayout) drawCell(i);
				}
			}
			if (relayout) layoutGrid();
		}
		if (gridOn != prevGrid) {
			drawSticks();
			drawNav();
		}
		apply();
	}

	// ---- Props -----------------------------------------------------------------------------------

	static inline var NEAR = 0.012;
	static inline var TWO_PI = 6.283185307179586;
	// Crossfade from sharp blades to the exposure-integrated disc and residual streaks.
	static inline var BLADE_RPM = 300.0;
	static inline var BLUR_RPM = 2400.0;

	/** The drone's props, motors and arms (or ducts), in 3D where the onboard camera sees them,
		redrawn every frame so the blades turn smoothly. At a normal field of view only the front
		props' tips reach into the lower corners; at a wide one the motors and arms show too. */
	function drawProps() {
		var g = props.graphics;
		g.clear();
		if (!propsOn || w <= 0) return;
		var now = flash.Lib.getTimer();
		var dt = pLast < 0 ? 0.0 : Math.min(0.1, (now - pLast) / 1000);
		pLast = now;
		for (m in 0...4) {
			if (Math.abs(pRpm[m]) > 10) pDir[m] = pRpm[m] > 0 ? 1 : -1;
			pPhase[m] = (pPhase[m] + pRpm[m] / 60 * TWO_PI * dt) % TWO_PI;
		}
		if (!pDucted)
			for (m in 0...4) drawArm(g, m);
		// far to near, so nearer parts cover farther ones
		var order = [0, 1, 2, 3];
		for (i in 1...4) {
			var j = i;
			while (j > 0 && dist2(order[j - 1]) < dist2(order[j])) {
				var s = order[j];
				order[j] = order[j - 1];
				order[j - 1] = s;
				j--;
			}
		}
		for (m in order) {
			var hx = pHub[m * 3], hy = pHub[m * 3 + 1], hz = pHub[m * 3 + 2];
			if (!inView(hx, hy, hz, pR * (pDucted ? 1.4 : 1.15))) continue;
			drawMotor(g, m);
			if (pDucted) drawDuct(g, m, false);
			drawProp(g, m);
			if (pDucted) drawDuct(g, m, true);
		}
	}

	inline function dist2(m:Int):Float {
		var x = pHub[m * 3], y = pHub[m * 3 + 1], z = pHub[m * 3 + 2];
		return x * x + y * y + z * z;
	}

	/** Whether a sphere around a camera-space point can show on screen. */
	function inView(x:Float, y:Float, z:Float, r:Float):Bool {
		if (z + r < NEAR) return false;
		var tw = pTan * w / h;
		var nx = 1 / Math.sqrt(1 + tw * tw), ny = 1 / Math.sqrt(1 + pTan * pTan);
		if ((x - z * tw) * nx > r || (-x - z * tw) * nx > r) return false;
		if ((y - z * pTan) * ny > r || (-y - z * pTan) * ny > r) return false;
		return true;
	}

	/** Adds a point to the polygon: base + u along the drone's right, v along its forward, o along
		its up. */
	inline function pt(bx:Float, by:Float, bz:Float, u:Float, v:Float, o:Float) {
		poly.push(bx + u * pAx[0] + v * pAx[3] + o * pAx[6]);
		poly.push(by + u * pAx[1] + v * pAx[4] + o * pAx[7]);
		poly.push(bz + u * pAx[2] + v * pAx[5] + o * pAx[8]);
	}

	/** Draws the polygon as one contour of the current fill: cut at the near plane, projected
		with the game camera's field of view; guards against near-plane screen-wide smear artifacts. */
	function contour(g:Graphics) {
		var n = Std.int(poly.length / 3);
		var f = h * 0.5 / pTan, cx = w * 0.5, cy = h * 0.5;
		var pts:Array<Float> = [];
		var minX = 1e9, maxX = -1e9, minY = 1e9, maxY = -1e9;
		for (i in 0...n) {
			var a = i * 3, b = ((i + 1) % n) * 3;
			var za = poly[a + 2], zb = poly[b + 2];
			var ina = za >= NEAR, inb = zb >= NEAR;
			if (ina) {
				var sx = cx + poly[a] / za * f, sy = cy - poly[a + 1] / za * f;
				pts.push(sx); pts.push(sy);
				if (sx < minX) minX = sx; if (sx > maxX) maxX = sx;
				if (sy < minY) minY = sy; if (sy > maxY) maxY = sy;
			}
			if (ina != inb) {
				var t = (NEAR - za) / (zb - za);
				var sx = cx + (poly[a] + t * (poly[b] - poly[a])) / NEAR * f;
				var sy = cy - (poly[a + 1] + t * (poly[b + 1] - poly[a + 1])) / NEAR * f;
				pts.push(sx); pts.push(sy);
				if (sx < minX) minX = sx; if (sx > maxX) maxX = sx;
				if (sy < minY) minY = sy; if (sy > maxY) maxY = sy;
			}
		}
		poly = [];
		if (pts.length < 6) return;
		var extreme = minX < -w * 0.6 || maxX > w * 1.6 || minY < -h * 0.6 || maxY > h * 1.6;
		if (extreme && (maxX - minX > w * 1.1 || maxY - minY > h * 1.1)) return;
		g.moveTo(pts[0], pts[1]);
		var j = 2;
		while (j < pts.length) {
			g.lineTo(pts[j], pts[j + 1]);
			j += 2;
		}
		g.lineTo(pts[0], pts[1]);
	}

	/** A circle (or arc) of radius r around the hub, at height o, as a contour. */
	function circle(g:Graphics, m:Int, r:Float, o:Float, segs:Int, reverse = false) {
		var hx = pHub[m * 3], hy = pHub[m * 3 + 1], hz = pHub[m * 3 + 2];
		for (i in 0...segs) {
			var t = (reverse ? segs - i : i) / segs * TWO_PI;
			pt(hx, hy, hz, Math.cos(t) * r, Math.sin(t) * r, o);
		}
		contour(g);
	}

	/** Whether the outside of a cylinder's wall faces the camera at angle t. */
	inline function facing(m:Int, t:Float, r:Float, o:Float):Bool {
		var c = Math.cos(t), s = Math.sin(t);
		var nx = c * pAx[0] + s * pAx[3], ny = c * pAx[1] + s * pAx[4], nz = c * pAx[2] + s * pAx[5];
		var px = pHub[m * 3] + nx * r + o * pAx[6], py = pHub[m * 3 + 1] + ny * r + o * pAx[7],
			pz = pHub[m * 3 + 2] + nz * r + o * pAx[8];
		return nx * px + ny * py + nz * pz < 0;
	}

	/** A cylinder's wall around the hub from height o1 down to o2: the half facing the camera,
		or the far half (seen from inside). */
	function wall(g:Graphics, m:Int, r:Float, o1:Float, o2:Float, segs:Int, front:Bool) {
		var hx = pHub[m * 3], hy = pHub[m * 3 + 1], hz = pHub[m * 3 + 2];
		for (i in 0...segs) {
			var t0 = i / segs * TWO_PI, t1 = (i + 1) / segs * TWO_PI;
			if (facing(m, (t0 + t1) * 0.5, r, (o1 + o2) * 0.5) != front) continue;
			var c0 = Math.cos(t0) * r, s0 = Math.sin(t0) * r, c1 = Math.cos(t1) * r, s1 = Math.sin(t1) * r;
			pt(hx, hy, hz, c0, s0, o1);
			pt(hx, hy, hz, c1, s1, o1);
			pt(hx, hy, hz, c1, s1, o2);
			pt(hx, hy, hz, c0, s0, o2);
			contour(g);
		}
	}

	/** The carbon arm from the frame's middle out under the motor, ending in the round motor mount. */
	function drawArm(g:Graphics, m:Int) {
		var dx = pHub[m * 3] - pC[0], dy = pHub[m * 3 + 1] - pC[1], dz = pHub[m * 3 + 2] - pC[2];
		var du = dx * pAx[0] + dy * pAx[1] + dz * pAx[2];
		var dv = dx * pAx[3] + dy * pAx[4] + dz * pAx[5];
		var dh = dx * pAx[6] + dy * pAx[7] + dz * pAx[8];
		var len = Math.sqrt(du * du + dv * dv);
		if (len < 1e-4) return;
		if (!inView(pC[0] + dx * 0.6, pC[1] + dy * 0.6, pC[2] + dz * 0.6, len * 0.5 + pR * 0.4)) return;
		var eu = du / len, ev = dv / len;
		var half = pR * 0.11, pad = pR * 0.25, o = dh - pR * 0.34;
		aE = [eu, ev, o];
		g.beginFill(0x17171A, 1.0);
		at(len * 0.7, -half);
		at(len - pad * 0.9, -half);
		for (i in 0...13) {
			var a = -Math.PI / 2 + i / 12 * Math.PI;
			at(len + Math.sin(a) * pad, -Math.cos(a) * pad);
		}
		at(len - pad * 0.9, half);
		at(len * 0.7, half);
		contour(g);
		g.endFill();
	}

	var aE:Array<Float> = [1, 0, 0];

	/** A point of the arm: s out along it, q across it. */
	function at(s:Float, q:Float) {
		pt(pC[0], pC[1], pC[2], aE[0] * s - aE[1] * q, aE[1] * s + aE[0] * q, aE[2]);
	}

	/** The motor's bell under the prop: its wall facing the camera and its top. */
	function drawMotor(g:Graphics, m:Int) {
		var rb = pR * 0.22, top = -pR * 0.05, bottom = -pR * 0.34;
		g.beginFill((five() ? 0x502078 : 0x1E1E22), 1.0);
		wall(g, m, rb, top, bottom, 20, true);
		g.endFill();
		g.beginFill((five() ? 0x9961D6 : 0x515961), 0.95);
		wall(g,m,rb,top,top-pR*0.024,24,true);
		wall(g,m,rb,bottom+pR*0.037,bottom+pR*0.021,24,true);
		g.endFill();
		g.beginFill(0x080A0F);
		wall(g,m,rb,top-pR*0.17,top-pR*0.22,24,true);
		g.endFill();
		g.beginFill(0xAF653C,0.8);
		wall(g,m,rb,top-pR*0.188,top-pR*0.207,24,true);
		g.endFill();
		var tx = pHub[m * 3] + top * pAx[6], ty = pHub[m * 3 + 1] + top * pAx[7], tz = pHub[m * 3 + 2] + top * pAx[8];
		if (tx * pAx[6] + ty * pAx[7] + tz * pAx[8] < 0) {
			g.beginFill((five() ? 0x7035AD : 0x34343A), 1.0);
			circle(g, m, rb, top, 20);
			g.endFill();
		}
	}

	/** A whoop's duct around the prop: the far half (seen from inside) before the prop, the near
		half after it. */
	function drawDuct(g:Graphics, m:Int, front:Bool) {
		if (rimOuter > 0) {
			// The inside is visible behind the propeller. The nearer wall
			// and molded lip cover it in front. Keep the centre open.
			var r = front ? rimOuter : rimInner;
			var bevel = 0.00052;
			g.beginFill(front ? 0x405D9C : 0x536FB3);
			wall(g, m, r, rimTop, -rimDepth, 48, front);
			g.endFill();
			g.beginFill(front ? 0x6580C0 : 0x93A7CD);
			wall(g, m, r, rimTop, rimTop - bevel, 48, front);
			g.endFill();
			if (front) {
				g.beginFill(rimOuter < 0.02 ? 0x62B1A5 : 0xADB6D0);
				circle(g, m, rimOuter, rimTop, 48);
				circle(g, m, rimInner, rimTop, 48, true);
				g.endFill();
			}
			return;
		}
		g.beginFill(front ? 0x141417 : 0x26262B, 1.0);
		wall(g, m, pR * 1.12, pR * 0.2, -pR * 0.45, 36, front);
		g.endFill();
		g.beginFill(front ? 0x51575E : 0x353B43, 0.9);
		wall(g,m,pR*1.12,pR*0.2,pR*0.164,36,front);
		g.endFill();
	}

	// Root to tip: swept, tapered polycarbonate with a raised leading edge.
	static var station = [0.13, 0.23, 0.38, 0.56, 0.73, 0.86, 0.95, 0.99, 1.0];
	static var chord = [0.32, 0.31, 0.255, 0.198, 0.16, 0.128, 0.09, 0.052, 0.0];

	// Measured from Innerscene's CC0 5136 front-left blade, normalized by radius.
	static var sweep5136 = [-0.012,-0.044,-0.078,-0.095,-0.128,-0.165,-0.195,-0.207,-0.21];
	static var chord5136 = [0.224,0.275,0.233,0.170,0.120,0.087,0.065,0.040,0.0];
	static var rise5136 = [0.021,0.058,0.050,0.039,0.027,0.019,0.015,0.009,0.0];
	inline function five():Bool return !pDucted && pBlades == 3 && pR >= 0.060 && pR <= 0.0675;

	function bladeEdge(m:Int, phase:Float, i:Int, edge:Float) {
		var r = station[i], d = pDir[m];
		var a = phase + d * (edge * chord[i] - 0.11*r - 0.32*r*r*r);
		var lift = edge * chord[i] * r * (0.62 - 0.43*r);
		if (five()) {
			a = phase + d * (sweep5136[i] + edge * chord5136[i]);
			lift = edge * rise5136[i];
		}
		pt(pHub[m*3], pHub[m*3+1], pHub[m*3+2], pR*r*Math.cos(a), pR*r*Math.sin(a), pR*lift);
	}

	function blades(g:Graphics, m:Int, phase:Float, lo:Float, hi:Float, color:Int, opacity:Float) {
		if (opacity < 0.004) return;
		g.beginFill(color, opacity);
		for (b in 0...pBlades) {
			var a = phase + b*TWO_PI/pBlades;
			for (i in 0...station.length) bladeEdge(m, a, i, hi);
			for (i in 1...station.length) bladeEdge(m, a, station.length-1-i, lo);
			contour(g);
		}
		g.endFill();
	}

	function drawProp(g:Graphics, m:Int) {
		if (pBroken & (1 << m) != 0) return;
		var rpm = Math.abs(pRpm[m]);
		var blur = Math.max(0., Math.min(1., (rpm-BLADE_RPM)/(BLUR_RPM-BLADE_RPM)));
		blur = blur*blur*(3-2*blur);
		if (blur > 0) {
			// Shutter-integrated coverage falls with blade chord / circumference.
			for (k in 0...8) {
				var width = five() ? chord5136 : chord;
				var a = pBlades * (width[k] + width[k+1]) / TWO_PI;
				g.beginFill((five() ? 0xC94A0F : 0x151921), Math.min(0.64, a*0.89)*blur);
				circle(g, m, pR*station[k+1], 0, 36);
				circle(g, m, pR*station[k], 0, 36, true);
				g.endFill();
			}
			// Residual blade streaks follow the real motor phase. Wider exposure at high RPM.
			var arc = Math.min(0.95, rpm*TWO_PI/60/1600);
			var alpha = blur * (0.16 - 0.095*arc);
			for (i in 0...4) {
				var a = pPhase[m] - pDir[m]*arc*i/3;
				blades(g, m, a, -1, 1, (five() ? 0xE4560F : 0x161B23), alpha);
			}
			blades(g, m, pPhase[m], 0.58, 1, (five() ? 0xFFBD78 : 0xCAD7E1), 0.09*blur);
		}
		var sharp = 1-blur;
		blades(g, m, pPhase[m], -1, 1, (five() ? 0xCF3808 : 0x10151C), 0.90*sharp);
		blades(g, m, pPhase[m], -0.18, 0.92, (five() ? 0xFF801F : 0x526172), 0.38*sharp);
		blades(g, m, pPhase[m], 0.77, 1, (five() ? 0xFFCC85 : 0xCAD6DD), 0.55*sharp);
		blades(g, m, pPhase[m], -1, -0.89, (five() ? 0x842504 : 0x879397), 0.29*sharp);
		// Moulded hub, bevelled locknut and exposed spindle.
		g.beginFill((five() ? 0xDE500F : 0x161A21)); circle(g,m,pR*0.168,0,24); g.endFill();
		g.beginFill(0x464D55); wall(g,m,pR*0.094,pR*0.062,0,12,true); g.endFill();
		g.beginFill(0x9DA4A8); circle(g,m,pR*0.096,pR*0.062,6); g.endFill();
		g.beginFill(0x20242A); circle(g,m,pR*0.071,pR*0.064,6); g.endFill();
		g.beginFill(0x80848A); circle(g,m,pR*0.038,pR*0.07,12); g.endFill();
	}
	// ---- Analog video ----------------------------------------------------------------------------

	/** Black bars beside the 4:3 picture and the faint dark lines between an analog field's lines. */
	function drawLines() {
		var g = lines.graphics;
		g.clear();
		var bw = wide ? w : Math.min(w, h * 4 / 3);
		var side = (w - bw) / 2;
		if (side > 0) {
			g.beginFill(0x000000, 1.0);
			g.drawRect(0, 0, side, h);
			g.drawRect(w - side, 0, side, h);
			g.endFill();
		}
		var lh = h / 480;
		var v = veil.graphics;
		v.clear();
		if (digital) return;
		// The look of a cheap analog camera and receiver: dark corners and blacks lifted to grey.
		var m = new Matrix();
		m.createGradientBox(bw * 1.25, h * 1.35, 0, side - bw * 0.125, -h * 0.175);
		v.beginGradientFill(GradientType.RADIAL, [0x000000, 0x000000, 0x000000], [0.0, 0.09, 0.43], [0, 170, 255], m);
		v.drawRect(side, 0, bw, h);
		v.endFill();
		v.beginFill(0x252D38, 0.085);
		v.drawRect(side, 0, bw, h);
		v.endFill();
		g.beginFill(0x100C18, 0.105);
		var y = 0.0;
		while (y < h) {
			g.drawRect(side, y, bw, lh * 0.9);
			y += lh * 2;
		}
		g.endFill();
	}

	// Strong-link DVR texture at video resolution, independent of RF loss.
	// Batch short horizontal luma runs, wide chroma patches and alternating field lines.
	function drawDvr(g:Graphics, side:Float, bw:Float) {
		var u = bw/720, v = h/480;
		fieldParity = 1-fieldParity;
		for (pass in 0...2) {
			g.beginFill(pass == 0 ? 0xFDFAED : 0x06101A, 0.105);
			for (i in 0...350) {
				var dx = 1 + Std.int(Math.random()*6);
				var x = Std.int(Math.random()*(720-dx));
				var y = 2*Std.int(Math.random()*240) + fieldParity;
				g.drawRect(side+x*u, y*v, dx*u, v);
			}
			g.endFill();
			// Correlated color noise occupies more samples than luma noise.
			g.beginFill(pass == 0 ? 0xCB426E : 0x19B2AC, 0.047);
			for (i in 0...72) {
				var dx = 6 + Std.int(Math.random()*31);
				var x = Std.int(Math.random()*(720-dx));
				var y = 2*Std.int(Math.random()*239);
				g.drawRect(side+x*u,y*v,dx*u,v*2);
			}
			g.endFill();
			g.beginFill(pass == 0 ? 0xFFFFE8 : 0x0B0522, 0.039);
			for (i in 0...33) {
				var y = 2*Std.int(Math.random()*240) + fieldParity;
				g.drawRect(side, y*v, bw, v);
			}
			g.endFill();
		}
		// Faint 8-line blocks suggest DVR quantization.
		g.beginFill(0x1C1227, 0.031);
		for (i in 0...54) {
			var x = Std.int(Math.random()*89)*8;
			var y = Std.int(Math.random()*60)*8;
			g.drawRect(side+x*u, y*v, u*16, v*8);
		}
		g.endFill();
	}

	/** Snow and torn lines, more as the signal gets worse; redrawn every frame. */
	function onFrame(_:Event) {
		if (menuOn && menuPanel != null) menuPanel.tickAnim();
		if (propsOn) {
			try {
				drawProps();
			} catch (e:Dynamic) {
				propErr = Std.string(e);
			}
		}
		if (!videoOn || digital) return;
		var g = snow.graphics;
		g.clear();
		var bw = wide ? w : Math.min(w, h * 4 / 3);
		var side = (w - bw) / 2;
		drawDvr(g, side, bw);
		if (sigCount > 0 && sigPic > 0) {
			drawSignal(g, side, bw);
			return;
		}
		var lh = h / 480;
		if (noise <= 0) return;
		var specks = Std.int(40 + noise * 1400);
		for (pass in 0...2) {
			g.beginFill(pass == 0 ? 0xFFFFFF : 0x000000, 0.18 + noise * 0.55);
			for (i in 0...Std.int(specks / 2)) {
				var sw = lh * (1 + Math.random() * 5);
				g.drawRect(side + Math.random() * (bw - sw), Math.floor(Math.random() * 480) * lh, sw, lh);
			}
			g.endFill();
		}
		if (noise > 0.25 && Math.random() < noise) {
			g.beginFill(0xFFFFFF, 0.08 + noise * 0.3);
			var band = Math.floor(Math.random() * 480) * lh;
			g.drawRect(side, band, bw, lh * (2 + Math.random() * 10 * noise));
			g.endFill();
		}
	}

	/** One field of libfpv's analog signal, line by line: snow where the picture is lost, grain,
		sparkles, a black edge where the line tore sideways, brightness swings, and the blanking
		lines rolling through when the receiver loses sync. */
	function drawSignal(g:Graphics, side:Float, bw:Float) {
		var n = sigCount, pic = sigPic;
		var lh = h / pic;
		var r = sigRoll - Math.floor(sigRoll);
		var off = Math.round(r * n);
		var px = bw / 640;
		var ys:Array<Float> = [];
		for (i in 0...n) ys.push(((i + off) % n) * lh);

		// Black: blanking lines and the edge a torn line leaves.
		g.beginFill(0x000000, 1.0);
		for (i in 0...n) {
			var y = ys[i];
			if (y >= h) continue;
			if (i >= pic) {
				g.drawRect(side, y, bw, lh);
				continue;
			}
			var sh = sig[i * 5 + 3];
			if (sh > 127) sh -= 256;
			if (sh != 0) {
				var sw = Math.abs(sh) / 127 * 0.25 * bw;
				g.drawRect(sh > 0 ? side : side + bw - sw, y, sw, lh);
			}
		}
		g.endFill();

		// Brightness swings, in steps of alpha so lines share fills.
		for (pass in 0...2) {
			for (step in 1...6) {
				var any = false;
				for (i in 0...pic) {
					var y = ys[i];
					if (y >= h) continue;
					var lo = sig[i * 5 + 4] / 255 - 0.5;
					if ((lo > 0) != (pass == 0)) continue;
					var q = Std.int(Math.min(5, Math.abs(lo) * 12));
					if (q != step) continue;
					if (!any) {
						g.beginFill(pass == 0 ? 0xFFFFFF : 0x000000, step * 0.12);
						any = true;
					}
					g.drawRect(side, y, bw, lh);
				}
				if (any) g.endFill();
			}
		}

		// Snow's grey veil where the picture fades out.
		for (step in 1...9) {
			var any = false;
			for (i in 0...pic) {
				var y = ys[i];
				if (y >= h) continue;
				var q = Math.round((1 - sig[i * 5 + 2] / 255) * 8);
				if (q != step) continue;
				if (!any) {
					g.beginFill(0x8A8A8A, step / 8 * 0.85);
					any = true;
				}
				g.drawRect(side, y, bw, lh);
			}
			if (any) g.endFill();
		}

		// Specks: snow and grain. Capped so a lost signal stays cheap to draw.
		var counts:Array<Int> = [];
		var total = 0.0;
		for (i in 0...pic) {
			var c = (1 - sig[i * 5 + 2] / 255) * 26 + sig[i * 5] / 255 * 14;
			counts.push(Std.int(c));
			total += c;
		}
		var scale = total > 1800 ? 1800 / total : 1.0;
		for (pass in 0...2) {
			g.beginFill(pass == 0 ? 0xF4F4F4 : 0x050505, 0.75);
			for (i in 0...pic) {
				var y = ys[i];
				if (y >= h) continue;
				var k = Std.int(counts[i] * scale * 0.5 + Math.random());
				for (_ in 0...k) {
					var sw = px * (1 + Math.random() * 4);
					g.drawRect(side + Math.random() * (bw - sw), y, sw, lh * 0.6);
				}
			}
			g.endFill();
		}

		// Sparkles: short bright streaks, the analog receiver's clicks.
		var left = 500;
		g.beginFill(0xFFFFFF, 0.95);
		for (i in 0...pic) {
			var y = ys[i];
			if (y >= h || left <= 0) continue;
			var d = sig[i * 5 + 1] / 255;
			d = d * d * d;
			var k = Std.int(d * 80 + Math.random());
			if (k > left) k = left;
			left -= k;
			for (_ in 0...k) {
				var sw = px * (2 + Math.random() * 6);
				g.drawRect(side + Math.random() * (bw - sw), y, sw, lh * 0.7);
			}
		}
		g.endFill();
	}

	/** libfpv's analog field from the mod: line count, picture lines, roll, and 5 bytes a line
		as hex. 0 lines: no signal data (digital, or the drone isn't flying). */
	public function fpv_signal(n:Int, pic:Int, roll:Float, hex:String):String {
		var want = n * 5;
		if (n <= 0 || hex.length < want * 2) {
			sigCount = 0;
			return "none";
		}
		if (sig.length != want) sig = [for (_ in 0...want) 0];
		for (i in 0...want)
			sig[i] = hexDigit(hex.charCodeAt(i * 2)) * 16 + hexDigit(hex.charCodeAt(i * 2 + 1));
		sigCount = n;
		sigPic = pic > 0 && pic <= n ? pic : n;
		sigRoll = roll;
		return n + " lines";
	}

	public function fpv_video(on:Bool, n:Float):String {
		videoOn = on;
		noise = Math.min(1.0, Math.max(0.0, n));
		if (!on || digital) snow.graphics.clear();
		drawLines();
		apply();
		return "ok";
	}

	// ---- Menu ------------------------------------------------------------------------------------

	function layoutMenu() {
		if (menuPanel != null) menuPanel.setStageSize(w, h);
	}

	public function fpv_menu(on:Bool, text:String, sel:Int, foot:String):String {
		try {
			if (measure()) layout();
			var wasOn = menuOn;
			menuOn = on;
			if (on) {
				menuPayload = text;
				menuSel = sel;
				menuFooter = foot;
				if (menuPanel != null) {
					if (!wasOn) menuPanel.onOpen();
					menuPanel.setStageSize(w, h);
					menuPanel.setData(text, sel, foot);
				}
			} else if (wasOn && menuPanel != null) {
				menuPanel.onClose();
			}
			apply();
			return w + "x" + h + (menuPanel != null && menuPanel.lastErr != "" ? " " + menuPanel.lastErr : "")
				+ (menuPanel != null ? "\t" + menuPanel.hits : "");
		} catch (e:Dynamic) {
			var ph = menuPanel != null ? menuPanel.dbgPhase : "null";
			var id = "";
			var msg = "";
			try { id = Std.string(Reflect.field(e, "errorID")); } catch (_:Dynamic) {}
			try { msg = Std.string(Reflect.field(e, "message")); } catch (_:Dynamic) {}
			return "err[" + ph + "]: " + Std.string(e) + " #" + id + " " + msg;
		}
	}

	// ---- Common ----------------------------------------------------------------------------------

	function apply() {
		if (measure()) layout();
		volts.visible = speed.visible = alt.visible = osdOn;
		if (dji != null) dji.visible = djiOn;
		if (a1 != null) a1.visible = a1On;
		grid.visible = gridOn;
		props.visible = propsOn;
		if (menuPanel != null) menuPanel.visible = menuOn;
		if (sticks != null) sticks.visible = sticksOn;
		if (crosshair != null) crosshair.visible = crosshairOn;
		if (navSprite != null) navSprite.visible = navOn;
		if (trickSprite != null) trickSprite.visible = trickOn;
		fx.visible = videoOn;
		snow.visible = !digital;
	}

	public function fpv_style(isDigital:Bool, isWide:Bool):String {
		if (isDigital != digital || isWide != wide) {
			if (isDigital != digital) snow.graphics.clear();
			digital = isDigital;
			wide = isWide;
			measure();
			layout();
		}
		apply();
		return w + "x" + h + (diag != "" ? " diag=" + diag : "");
	}

	public function fpv_osd(on:Bool, v:String, s:String, a:String):String {
		if (v == "__props__") return fpv_props(on, s);
		var prevA1 = a1On;
		if (on && v == "dji") {
			osdOn = false;
			djiOn = true;
			a1On = false;
			if (prevA1 != a1On) { drawSticks(); drawNav(); drawCrosshair(); }
			apply();
			if (dji != null) dji.updateState(s, a);
			return w + "x" + h;
		}
		if (on && v == "a1") {
			osdOn = false;
			djiOn = false;
			a1On = true;
			if (prevA1 != a1On) { drawSticks(); drawNav(); drawCrosshair(); }
			apply();
			if (a1 != null) a1.updateState(s, a);
			return w + "x" + h;
		}
		djiOn = false;
		a1On = false;
		osdOn = on;
		if (on) {
			if (volts.text != v) volts.text = v;
			if (speed.text != s) speed.text = s;
			if (alt.text != a) alt.text = a;
		}
		if (prevA1 != a1On) { drawSticks(); drawNav(); drawCrosshair(); }
		apply();
		return w + "x" + h;
	}

	function drawSticks() {
		if (sticks == null) return;
		var g = sticks.graphics;
		g.clear();
		if (!sticksOn || w <= 10 || h <= 10) return;
		var box = osdBox();
		var sc = Math.min(h / 1080.0, w / 1920.0);
		var sz = 88.0 * sc;
		var gap = 24.0 * sc;
		var pad = 9.0 * sc;
		var cx = box.x + box.w * 0.5;
		var y0 = box.y + (a1On ? 186.0 : ((navOn && navRadarOn) ? 102.0 : 24.0)) * sc;
		var xs = [cx - gap * 0.5 - sz, cx + gap * 0.5];
		var cols = [0xFF3D8B, 0xFF8A3D]; // Left: Vice Pink, Right: Sunset Orange
		var ax = [stAx[3], stAx[0]];
		var ay = [stAx[2], stAx[1]];
		for (i in 0...2) {
			var gx = xs[i];
			var col = cols[i];
			// Outer soft ambient sunset glow behind card
			g.beginFill(col, 0.14);
			g.drawRoundRect(gx - 2.5 * sc, y0 - 2.5 * sc, sz + 5.0 * sc, sz + 5.0 * sc, 12.0 * sc);
			g.endFill();
			// Deep plum-obsidian glass body with Vice pink/orange rim
			g.lineStyle(Math.max(1.2, 2.0 * sc), col, 0.82);
			g.beginFill(0x18101C, 0.62);
			g.drawRoundRect(gx, y0, sz, sz, 10.0 * sc);
			g.endFill();
			// Subtle inner white top/edge specular hairline
			g.lineStyle(Math.max(0.8, 1.0 * sc), 0xFFFFFF, 0.14);
			g.drawRoundRect(gx + 2.0 * sc, y0 + 2.0 * sc, sz - 4.0 * sc, sz - 4.0 * sc, 8.0 * sc);
			// Crisp center crosshair + center pip
			g.lineStyle(Math.max(0.9, 1.0 * sc), 0xFFFFFF, 0.22);
			g.moveTo(gx + sz * 0.5, y0 + 6.0 * sc);
			g.lineTo(gx + sz * 0.5, y0 + sz - 6.0 * sc);
			g.moveTo(gx + 6.0 * sc, y0 + sz * 0.5);
			g.lineTo(gx + sz - 6.0 * sc, y0 + sz * 0.5);
			g.drawCircle(gx + sz * 0.5, y0 + sz * 0.5, 4.0 * sc);
			g.lineStyle();
			var nx = Math.max(-1.0, Math.min(1.0, ax[i]));
			var ny = Math.max(-1.0, Math.min(1.0, ay[i]));
			var dx = gx + pad + (nx + 1.0) * 0.5 * (sz - pad * 2.0);
			var dy = y0 + sz - pad - (ny + 1.0) * 0.5 * (sz - pad * 2.0);
			// Vector stick travel trail
			g.lineStyle(Math.max(1.2, 2.2 * sc), col, 0.78);
			g.moveTo(gx + sz * 0.5, y0 + sz * 0.5);
			g.lineTo(dx, dy);
			g.lineStyle();
			// Concentric Vice halo + dark rim + crisp white center bead
			g.beginFill(col, 0.26);
			g.drawCircle(dx, dy, 10.0 * sc);
			g.endFill();
			g.beginFill(col, 0.88);
			g.drawCircle(dx, dy, 6.4 * sc);
			g.endFill();
			g.beginFill(0x18101C, 0.90);
			g.drawCircle(dx, dy, 4.4 * sc);
			g.endFill();
			g.beginFill(0xFFFFFF, 0.98);
			g.drawCircle(dx, dy, 3.2 * sc);
			g.endFill();
		}
	}

	/** Apart from fpv_props_inner: a nullable Int in there makes GTA VI's Scaleform refuse the whole
		function (TypeError #1014), and the props, sticks, radar and tricks go with it. */
	function setGuides(lines:String):String {
		guideLines = pint([lines], 0);
		drawGuides();
		apply();
		return "ok";
	}

	/** White with a dark edge, so they show on sky and street alike. The picture's shape, not the OSD's. */
	function drawGuides() {
		if (guides == null) return;
		var g = guides.graphics;
		g.clear();
		if (guideLines == 0 || w <= 10 || h <= 10) return;
		var bw = wide ? w : Math.min(w, h * 4 / 3), x = (w - bw) / 2;
		var t = Math.max(1.0, h / 1080.0 * 1.4);
		for (pass in 0...2) {
			if (pass == 0) g.lineStyle(t * 2.4, 0x000000, 0.22) else g.lineStyle(t, 0xFFFFFF, 0.55);
			if (guideLines & 1 != 0) for (i in 1...3) {
				g.moveTo(x + bw * i / 3, 0); g.lineTo(x + bw * i / 3, h);
				g.moveTo(x, h * i / 3); g.lineTo(x + bw, h * i / 3);
			}
			if (guideLines & 2 != 0) {
				g.moveTo(x, 0); g.lineTo(x + bw, h);
				g.moveTo(x + bw, 0); g.lineTo(x, h);
			}
		}
		g.lineStyle();
	}

	function drawCrosshair() {
		if (crosshair == null) return;
		var g = crosshair.graphics;
		g.clear();
		if (!crosshairOn || a1On || w <= 10 || h <= 10) return;
		var box = osdBox();
		var sc = Math.min(h / 1080.0, w / 1920.0);
		var cx = box.x + box.w * 0.5;
		var cy = box.y + box.h * 0.5;
		var gap = 5.5 * sc;
		var arm = 12.5 * sc;
		// Dark outline shadow pass + crisp high-visibility white reticle + center pinpoint
		g.lineStyle(Math.max(2.6, 3.6 * sc), 0x000000, 0.65);
		g.moveTo(cx - arm, cy); g.lineTo(cx - gap, cy);
		g.moveTo(cx + gap, cy); g.lineTo(cx + arm, cy);
		g.moveTo(cx, cy - arm); g.lineTo(cx, cy - gap);
		g.moveTo(cx, cy + gap); g.lineTo(cx, cy + arm);
		g.lineStyle(Math.max(1.4, 2.0 * sc), 0xFFFFFF, 0.94);
		g.moveTo(cx - arm, cy); g.lineTo(cx - gap, cy);
		g.moveTo(cx + gap, cy); g.lineTo(cx + arm, cy);
		g.moveTo(cx, cy - arm); g.lineTo(cx, cy - gap);
		g.moveTo(cx, cy + gap); g.lineTo(cx, cy + arm);
		g.lineStyle();
		g.beginFill(0x000000, 0.72);
		g.drawCircle(cx, cy, Math.max(2.0, 2.8 * sc));
		g.endFill();
		g.beginFill(0xFFFFFF, 0.96);
		g.drawCircle(cx, cy, Math.max(1.2, 1.7 * sc));
		g.endFill();
	}

	static function wrap180(deg:Float):Float {
		var d = deg % 360.0;
		if (d > 180.0) d -= 360.0;
		if (d < -180.0) d += 360.0;
		return d;
	}

	function placeVice(t:TextField, fName:String, align:TextFormatAlign, x:Float, y:Float, width:Float, size:Int, color:Int, alpha:Float = 1.0) {
		var keep = t.text;
		var fmt = new TextFormat(fName, size, color, null, null, null, null, null, align);
		t.defaultTextFormat = fmt;
		t.x = x;
		t.y = y;
		t.width = width;
		t.height = size * 1.45;
		t.alpha = alpha;
		t.filters = [new GlowFilter(0x000000, 0.95, 3, 3, 4, 1)];
		t.text = keep;
		t.setTextFormat(fmt);
	}

	function drawNav() {
		if (navGfx == null) return;
		var g = navGfx.graphics;
		g.clear();
		for (tf in navTicksTf) tf.visible = false;
		navHomeTf.visible = false;
		navWpTf.visible = false;
		navPmTf.visible = false;
		navRthTf.visible = false;
		if (!navOn || w <= 10 || h <= 10) return;

		var box = osdBox();
		var sc = Math.min(h / 1080.0, w / 1920.0);
		var cx = box.x + box.w * 0.5;

		// 1. 1:1 GTA VI-Style Compass Ribbon (Track bar + circular heading puck + lightweight cardinals + custom H / WP)
		if (navRadarOn) {
			var rw = 640.0 * sc;
			var rx = cx - rw * 0.5;
			var ry = box.y + 18.0 * sc;
			var lineY = ry + 11.0 * sc;
			var iconY = lineY + 22.0 * sc;
			var pxPerDeg = (rw - 48.0 * sc) / 140.0;
			var softShadow:Array<flash.filters.BitmapFilter> = [new GlowFilter(0x000000, 0.75, 2.5, 2.5, 2.5, 1)];

			// Thin horizontal GTA VI track bar
			g.beginFill(0x161920, 0.48);
			g.lineStyle(Math.max(0.8, 1.0 * sc), 0xFFFFFF, 0.10);
			g.drawRoundRect(rx, lineY - 1.5 * sc, rw, 3.0 * sc, 1.5 * sc);
			g.endFill();
			g.lineStyle();

			// Center circular white-arrow heading puck
			g.beginFill(0x000000, 0.90);
			g.drawCircle(cx, lineY, 11.0 * sc);
			g.endFill();
			g.beginFill(0x1E2128, 0.94);
			g.drawCircle(cx, lineY, 9.0 * sc);
			g.endFill();
			g.beginFill(0xFFFFFF, 0.96);
			g.moveTo(cx, lineY - 5.2 * sc);
			g.lineTo(cx + 4.2 * sc, lineY + 4.2 * sc);
			g.lineTo(cx, lineY + 2.0 * sc);
			g.lineTo(cx - 4.2 * sc, lineY + 4.2 * sc);
			g.lineTo(cx, lineY - 5.2 * sc);
			g.endFill();

			// Clean lightweight cardinals (N, E, S, W only) scaled subtly toward center
			var cardAngles = [0.0, 90.0, 180.0, 270.0];
			var cardLabels = ["N", "E", "S", "W"];
			var used = 0;
			for (ci in 0...4) {
				var diff = wrap180(cardAngles[ci] - navHdg);
				if (Math.abs(diff) > 68.0) continue;
				if (used < navTicksTf.length) {
					var tx = cx + diff * pxPerDeg;
					var edge = 1.0 - Math.min(1.0, Math.abs(diff) / 68.0);
					var sz = Math.round(Math.max(10, (12.0 + 3.5 * edge) * sc));
					var tf = navTicksTf[used++];
					tf.visible = true;
					tf.text = cardLabels[ci];
					placeVice(tf, fViceBold, TextFormatAlign.CENTER, tx - 16.0 * sc, iconY - sz * 0.65, 32.0 * sc, sz, 0xFFFFFF, 0.68 + 0.32 * edge);
					tf.filters = softShadow;
				}
			}

			// Custom Home Point (H) badge on cardinal row (warm amber #FFAE2B + dark outline + snug white distance)
			var hClamp = Math.max(-68.0, Math.min(68.0, navHomeDeg));
			var hx = cx + hClamp * pxPerDeg;
			var hR = 11.5 * sc;
			g.beginFill(0x000000, 0.88);
			g.drawCircle(hx, iconY, hR);
			g.endFill();
			AntigravityIcons.draw(g, AntigravityIcons.HOME_CIRCLE_H, hx - 9.5 * sc, iconY - 9.5 * sc, (19.0 * sc) / 24.0, 0xFFAE2B, 1.0, false);
			var hPrefix = navHomeDeg < -68.0 ? "< " : (navHomeDeg > 68.0 ? "> " : "");
			navHomeTf.visible = true;
			navHomeTf.text = hPrefix + Math.round(navHomeDist) + "m";
			var hbx = Math.max(rx, Math.min(rx + rw - 72.0 * sc, hx - 36.0 * sc));
			placeVice(navHomeTf, fViceBody, TextFormatAlign.CENTER, hbx, iconY + hR + 2.0 * sc, 72.0 * sc, Math.round(Math.max(10, 12.5 * sc)), 0xFFFFFF);
			navHomeTf.filters = softShadow;

			// Custom GTA VI-style Waypoint badge (4 white outer arcs + center teal teardrop pin, same size as (H) badge)
			if (navWpOn) {
				var wClamp = Math.max(-68.0, Math.min(68.0, navWpDeg));
				var wx = cx + wClamp * pxPerDeg;
				AntigravityIcons.drawWaypointBadge(g, wx, iconY, hR);

				navWpTf.visible = true;
				navWpTf.text = Math.round(navWpDist) + "m";
				var wbx = Math.max(rx, Math.min(rx + rw - 72.0 * sc, wx - 36.0 * sc));
				var wpY = Math.abs(wx - hx) < 44.0 * sc ? (iconY + hR + 15.0 * sc) : (iconY + hR + 2.0 * sc);
				placeVice(navWpTf, fViceBody, TextFormatAlign.CENTER, wbx, wpY, 72.0 * sc, Math.round(Math.max(10, 12.5 * sc)), 0xFFFFFF);
				navWpTf.filters = softShadow;
			}
		}

		// 2. RTH Autonomous Flight Status Pill (suppressed in Antigravity A1 since A1 shows native RTH HUD)
		if (navRth > 0 && !a1On) {
			var sticksY = (navOn && navRadarOn) ? 102.0 : 24.0;
			var rthY = box.y + (sticksOn ? (sticksY + 100.0) : ((navOn && navRadarOn) ? 94.0 : 24.0)) * sc;
			var sz = Math.round(Math.max(10, 13.0 * sc));
			navRthTf.visible = true;
			navRthTf.text = navRth == 1 ? "RTH · CLIMBING  ·  MOVE STICKS TO CANCEL"
				: (navRth == 2 ? "RTH · RETURNING HOME  ·  MOVE STICKS TO CANCEL" : "RTH · AUTO LANDING  ·  MOVE STICKS TO TAKE OVER");
			placeVice(navRthTf, fViceBold, TextFormatAlign.LEFT, 0, 0, 800.0 * sc, sz, 0xFFFFFF);
			var tw = navRthTf.textWidth;
			var padL = 12.0 * sc;
			var barW = 3.5 * sc;
			var icoSz = 16.0 * sc;
			var padR = 14.0 * sc;
			var ph = 30.0 * sc;
			var pw = padL + barW + 8.0 * sc + icoSz + 8.0 * sc + tw + padR;
			var px = cx - pw * 0.5;
			var accCol = navRth == 3 ? 0xFF3D8B : 0xFFAE2B;

			g.beginFill(0x000000, 0.36);
			g.drawRoundRect(px + 1.5 * sc, rthY + 2.5 * sc, pw, ph, 7.0 * sc);
			g.endFill();

			g.beginFill(0x120E18, 0.86);
			g.lineStyle(Math.max(1.0, 1.4 * sc), accCol, 0.78);
			g.drawRoundRect(px, rthY, pw, ph, 7.0 * sc);
			g.endFill();
			g.lineStyle();

			var barH = 16.0 * sc;
			g.beginFill(accCol, 1.0);
			g.drawRoundRect(px + padL, rthY + (ph - barH) * 0.5, barW, barH, 2.0 * sc);
			g.endFill();

			var icoX = px + padL + barW + 8.0 * sc;
			var icoY = rthY + (ph - icoSz) * 0.5;
			AntigravityIcons.draw(g, AntigravityIcons.HOME_CIRCLE_H, icoX, icoY, icoSz / 24.0, accCol, 1.0, false);

			navRthTf.x = icoX + icoSz + 8.0 * sc;
			navRthTf.y = rthY + (ph - navRthTf.textHeight) * 0.44;
			navRthTf.width = tw + 8.0 * sc;
		}

		// 3. In-View / Edge-Clamped Antigravity A1 V2.0 Home Point Marker
		if (navPmMode > 0) {
			var distLabel = Math.round(navPmDist) + "m";
			if (navPmMode == 1) {
				var px = box.x + navPmU * box.w;
				var py = box.y + navPmV * box.h;
				var cScale = (22.0 * sc) / 24.0;
				var half = 11.0 * sc;
				AntigravityIcons.draw(g, AntigravityIcons.HOME_POINT_DOWN, px - half, py - half, cScale, 0xFFAE2B, 1.0, true);
				navPmTf.visible = true;
				navPmTf.text = distLabel;
				placeVice(navPmTf, fViceBold, TextFormatAlign.CENTER, px - 56.0 * sc, py - half - 20.0 * sc, 112.0 * sc, Math.round(Math.max(10, 13.0 * sc)), 0xFFAE2B);
			} else if (navPmMode == 2) {
				var hx = box.x + 52.0 * sc;
				var hy = box.y + box.h * 0.40;
				var hScale = (32.0 * sc) / 40.0;
				var hH = 27.46 * hScale;
				AntigravityIcons.draw(g, AntigravityIcons.HOME_POINT, hx, hy - hH * 0.5, hScale, 0xFFAE2B, 1.0, true);
				navPmTf.visible = true;
				navPmTf.text = distLabel;
				placeVice(navPmTf, fViceBold, TextFormatAlign.CENTER, hx - 12.0 * sc, hy + hH * 0.5 + 3.0 * sc, 64.0 * sc, Math.round(Math.max(10, 13.0 * sc)), 0xFFAE2B);
			} else if (navPmMode == 3) {
				var rx = box.x + box.w - 52.0 * sc;
				var hy = box.y + box.h * 0.40;
				var hScale = (32.0 * sc) / 40.0;
				var hH = 27.46 * hScale;
				AntigravityIcons.drawMirrored(g, AntigravityIcons.HOME_POINT, rx, hy - hH * 0.5, hScale, 0xFFAE2B, 1.0, true);
				navPmTf.visible = true;
				navPmTf.text = distLabel;
				placeVice(navPmTf, fViceBold, TextFormatAlign.CENTER, rx - 52.0 * sc, hy + hH * 0.5 + 3.0 * sc, 64.0 * sc, Math.round(Math.max(10, 13.0 * sc)), 0xFFAE2B);
			}
		}
	}

	function piece():ComboPiece {
		var p = new ComboPiece();
		trickSprite.addChild(p);
		trickPieces.push(p);
		return p;
	}

	inline function clamp01(v:Float):Float return Math.max(0.0, Math.min(1.0, v));

	function drawTricks() {
		if (trickGfx == null) return;
		var g = trickGfx.graphics;
		g.clear();
		var gt = trickTop.graphics;
		gt.clear();
		for (t in [trickComboTf, trickMultTf, trickChainTf, trickScoreTf, trickNewTf, trickSessionTf]) {
			t.visible = false;
			t.rotation = 0; // placeVice sizes the box, which must be done unturned
		}
		for (t in trickListTf) t.visible = false;
		for (p in trickPieces) {
			p.visible = false;
			p.setUrl(trickUrl);
		}
		if (!trickOn || w <= 10 || h <= 10) return;

		var box = osdBox();
		var sc = Math.min(box.h / 1080.0, box.w / 1920.0);
		// The art is drawn at TRICK_ART of its 1080p size. The right column sits left of the DJI
		// gimbal ladder and below the recording/storage lines (DjiOsd.hx, top right).
		var hs = sc * TRICK_ART;
		var right = box.x + box.w - 150.0 * sc;
		var left = box.x + 48.0 * sc;
		var top = box.y + 150.0 * sc;
		var art = trickUrl != "";
		drawTrickList(left, box.y + 34.0 * sc, sc, hs, art);
		if (art) drawComboArt(gt, right, top, hs) else drawComboShapes(g, right, top, hs);
	}

	static inline var TRICK_ART = 0.6;
	/** The lean of the points tag and the brush tag art, in degrees (measured from the PNGs'
		edges); the numbers on them are turned to match. */
	static inline var TAG_TILT = -6.5;
	static inline var BRUSH_TILT = -12.0;

	/** Turns a placed TextField `deg` degrees about the centre of its box (Flash turns about the
		top-left corner, so the corner is moved to keep the centre still). */
	static function turnAboutCentre(t:TextField, deg:Float) {
		var hw = t.width * 0.5;
		var hh = t.height * 0.5;
		var cx = t.x + hw;
		var cy = t.y + hh;
		var r = deg * Math.PI / 180.0;
		var c = Math.cos(r);
		var s = Math.sin(r);
		t.rotation = deg;
		t.x = cx - (hw * c - hh * s);
		t.y = cy - (hw * s + hh * c);
	}

	/** Left column: the session score (top left, small), and under it the combo's tricks, newest
		on top. `osc` is the OSD scale, `sc` the art scale. */
	function drawTrickList(left:Float, top:Float, osc:Float, sc:Float, art:Bool) {
		var y = top;
		var scoreSize = Math.round(Math.max(11, 24.0 * osc));
		if (trickSession > 0 && trickSessionAlpha > 0) {
			trickSessionTf.visible = true;
			var showHigh = (trickSessionAlpha > 100 && trickBest > 0);
			var alpha = showHigh ? ((trickSessionAlpha - 100) / 100.0) : (trickSessionAlpha / 100.0);
			trickSessionTf.text = showHigh
				? ((trickSession >= trickBest ? "NEW HIGH SCORE " : "HIGH SCORE ") + commas(trickBest))
				: ("SCORE " + commas(trickSession));
			placeVice(trickSessionTf, fViceItalic, TextFormatAlign.LEFT, left, y, 600.0 * osc, scoreSize, showHigh ? 0xFF8A3D : 0xFFFFFF, alpha);
		}
		y += scoreSize * 1.6;
		if (trickPhase != 1 || trickChain == "") return;

		var items = trickChain.split(",");
		var flash = clamp01(trickFlash / 100.0);
		var row = 0;
		var i = items.length - 1;
		while (i >= 0 && row < pList.length) {
			var kv = items[i].split(":");
			var key = kv[0];
			var count = kv.length > 1 ? pint(kv, 1) : 1;
			var newest = row == 0;
			var s = newest ? 1.15 + 0.2 * flash : 0.85;
			var a = newest ? 1.0 : 0.8;
			var sticker = key;
			var label = count > 1 ? "×" + count : "";
			if (key == "roll" && count == 2) {
				sticker = "double-roll";
				label = "";
			} else if (key == "roll" && count == 3) {
				sticker = "triple-roll";
				label = "";
			}
			var rowH = (art ? 96.0 : 44.0) * s * sc;
			var tx = left;
			if (art && pList[row].show(sticker, left, y, s * sc, a)) {
				tx = left + pList[row].pw * s * sc + 6.0 * sc;
			} else {
				label = trickName(key) + (count > 1 ? " ×" + count : "");
			}
			if (label != "") {
				var ls = Math.round(Math.max(11, 44.0 * s * sc));
				var tf = trickListTf[row];
				tf.visible = true;
				tf.text = label;
				placeVice(tf, fViceItalic, TextFormatAlign.LEFT, tx, y + rowH * 0.5 - ls * 0.74, 520.0 * sc, ls, 0xFFFFFF, a);
			}
			y += rowH + 4.0 * sc;
			row++;
			i--;
		}
		if (trickOlder > 0) {
			trickChainTf.visible = true;
			trickChainTf.text = "+" + trickOlder + " more";
			placeVice(trickChainTf, fViceItalic, TextFormatAlign.LEFT, left, y + 2.0 * sc, 400.0 * osc, Math.round(Math.max(10, 18.0 * osc)), 0xFFFFFF, 0.75);
		}
	}

	static function trickName(key:String):String {
		return switch (key) {
			case "roll": "Roll";
			case "flip": "Flip";
			case "split-s": "Split-S";
			case "inverted-yaw": "Inverted Yaw";
			case "power-dive": "Power Dive";
			case "power-loop": "Power Loop";
			case "matty-flip": "Matty Flip";
			case "skim": "Skim";
			case "gap": "Gap";
			case "yaw-spin": "Yaw Spin";
			case "rewind": "Rewind";
			case "juicy-flick": "Juicy Flick";
			case "barani": "Barani";
			case "stall": "Stall";
			case "wall-ride": "Wall Ride";
			case "building-dive": "Building Dive";
			case "knife-edge": "Knife Edge";
			case "snap-roll": "Snap Roll";
			case "near-miss": "Near Miss";
			case "rubiks-cube": "Rubik's Cube";
			case "slide": "Slide";
			case "orbit": "Orbit";
			case "barrel-roll": "Barrel Roll";
			case "immelmann": "Immelmann";
			case "grind": "Grind";
			case "backwards-dive": "Backwards Dive";
			case "trippy-spin": "Trippy Spin";
			case "vanny-roll": "Vanny Roll";
			case "blind-loop": "Blind Loop";
			case "wall-tap": "Wall Tap";
			case "ceiling-tap": "Ceiling Tap";
			case "perch": "Perch";
			default: key;
		}
	}

	function multKey():String {
		return "x" + Std.int(Math.max(1, Math.min(10, trickMult)));
	}

	/** Right column from the sheet art (layout from design/combo-counter/assemble_mockups.py). */
	function drawComboArt(gt:Graphics, right:Float, top:Float, sc:Float) {
		if (trickPhase == 1) {
			// Banner 640 wide; the drained part of the timer shows as a darkened copy underneath.
			var bx = right - 640.0 * sc;
			var bh = 253.0 * sc;
			var frac = clamp01(trickTimer / 100.0);
			pBannerDim.show("banner", bx, top, sc);
			pBannerDim.tint(0.32, 0.26, 0.38);
			pBanner.show("banner", bx, top, sc, 1.0, frac >= 1.0 ? 1.0 : 0.07 + 0.86 * frac, 70.0);
			pBanner.tint(1.0, 1.0, 1.0);
			var mid = top + bh * 0.5;
			pCombo.show("combo-word", bx + 70.0 * sc, mid - 157.0 * 0.5 * sc - 4.0 * sc, sc);
			var mk = multKey();
			var r = ComboSheet.rect(mk);
			var pop = 1.0 + 0.25 * clamp01(trickFlash / 100.0);
			var cx = right + 24.0 * sc - r[2] * 0.5 * sc;
			var cy = mid - 26.0 * sc;
			pMult.show(mk, cx - r[2] * 0.5 * sc * pop, cy - r[3] * 0.5 * sc * pop, sc * pop);
			// Points tag, 250 wide, tucked under the banner's right end.
			var ty = top + bh - 20.0 * sc;
			pTag.show("points-tag", right - 250.0 * sc, ty, sc);
			var ss = Math.round(50.0 * sc);
			trickScoreTf.visible = true;
			trickScoreTf.text = commas(trickScore);
			placeVice(trickScoreTf, fViceItalic, TextFormatAlign.CENTER, right - 250.0 * sc, ty + 145.0 * 0.5 * sc - ss * 0.74, 250.0 * sc, ss, 0xFFFFFF);
			turnAboutCentre(trickScoreTf, TAG_TILT);
		} else if (trickPhase == 2) {
			// Banked: the badge with the multiplier, and the points it added on the brush tag.
			var t = clamp01(trickShow / 100.0);
			var alp = Math.min(1.0, t * 3.0);
			var pop = t > 0.85 ? 1.0 + (t - 0.85) * 1.2 : 1.0;
			var cx = right - 429.0 * 0.5 * sc;
			pBadge.show("vi-badge", cx - 429.0 * 0.5 * sc * pop, top - 20.0 * sc, sc * pop, alp);
			var mk = multKey();
			var r = ComboSheet.rect(mk);
			var ms = 170.0 / 197.0 * sc * pop;
			pMult.show(mk, cx + 20.0 * sc - r[2] * 0.5 * ms, top + 60.0 * sc, ms, alp);
			var cs = 96.0 / 157.0 * sc * pop;
			pCombo.show("combo-word", cx + 10.0 * sc - 345.0 * 0.5 * cs, top + 210.0 * sc, cs, alp);
			var by = top + 300.0 * sc;
			var bx = right - 350.0 * sc;
			pBrush.show("brush-tag", bx, by, sc, alp);
			var ss = Math.round(58.0 * sc);
			trickScoreTf.visible = true;
			trickScoreTf.text = "+" + commas(trickScore);
			placeVice(trickScoreTf, fViceItalic, TextFormatAlign.CENTER, bx, by + 186.0 * 0.5 * sc - ss * 0.74, 360.0 * sc, ss, 0xFFFFFF, alp);
			turnAboutCentre(trickScoreTf, BRUSH_TILT);
		} else if (trickPhase == 3) {
			// Bailed: the cracked banner tipped 6 degrees, BAILED on it, the lost points struck through.
			var t = clamp01(trickShow / 100.0);
			var alp = Math.min(1.0, t * 3.0);
			var th = -6.0 * Math.PI / 180.0;
			var cos = Math.cos(th);
			var sin = Math.sin(th);
			var ox = right - 640.0 * sc;
			var oy = top + 77.0 * sc;
			pCracked.show("banner-cracked", ox, oy, sc, alp, 1.0, 0.0, -6.0);
			// The banner's centre, then the word's corner from it, both turned with the banner.
			var ccx = ox + (320.0 * cos - 129.0 * sin) * sc;
			var ccy = oy + (320.0 * sin + 129.0 * cos) * sc;
			pBailed.show("bailed-word", ccx + (-132.0 * cos + 60.0 * sin) * sc, ccy + (-132.0 * sin - 60.0 * cos) * sc, sc, alp, 1.0, 0.0, -6.0);
			var y = top + 300.0 * sc;
			var ss = Math.round(50.0 * sc);
			trickScoreTf.visible = true;
			trickScoreTf.text = commas(trickScore);
			placeVice(trickScoreTf, fViceItalic, TextFormatAlign.RIGHT, right - 320.0 * sc, y, 300.0 * sc, ss, 0xB8BCC4, alp);
			var sw = trickScoreTf.textWidth + 16.0 * sc;
			var x1 = right - 20.0 * sc - sw;
			var x2 = right - 12.0 * sc;
			gt.lineStyle(Math.max(3.0, 12.0 * sc), 0x0E0812, alp);
			gt.moveTo(x1, y + ss * 0.95);
			gt.lineTo(x2, y + ss * 0.55);
			gt.lineStyle(Math.max(2.0, 6.0 * sc), 0xFF3D8B, alp);
			gt.moveTo(x1, y + ss * 0.95);
			gt.lineTo(x2, y + ss * 0.55);
			gt.lineStyle();
		}
	}

	/** Right column as plain shapes, while the art texture is still uploading (or failed). */
	function drawComboShapes(g:Graphics, right:Float, top:Float, sc:Float) {
		var ol = Math.max(1.5, 4.0 * sc);
		var bw = 560.0 * sc;
		var bh = 96.0 * sc;
		var sk = 30.0 * sc;
		var bx = right - bw;

		if (trickPhase == 1) {
			slant(g, bx + 6.0 * sc, top + 7.0 * sc, bw, bh, sk, 0x000000, 0.35);
			var m = new Matrix();
			m.createGradientBox(bw, bh, 0, bx, top);
			g.lineStyle(ol, 0x0E0812, 1.0);
			g.beginGradientFill(GradientType.LINEAR, [0xFF8A3D, 0xFF3D8B], [1.0, 1.0], [0, 255], m);
			fillPoly(g, [bx + sk, top, right, top, right - sk, top + bh, bx, top + bh]);
			g.endFill();
			g.lineStyle();
			var frac = clamp01(trickTimer / 100.0);
			var d = frac * (bw - sk);
			if (frac < 1.0) {
				g.beginFill(0x18101C, 0.55);
				fillPoly(g, [bx + sk + d, top, right, top, right - sk, top + bh, bx + d, top + bh]);
				g.endFill();
			}
			var cs = Math.round(56.0 * sc);
			trickComboTf.visible = true;
			trickComboTf.text = "COMBO";
			placeVice(trickComboTf, fViceItalic, TextFormatAlign.LEFT, bx + sk + 22.0 * sc, top + bh * 0.5 - cs * 0.74, 320.0 * sc, cs, 0xFFFFFF);
			var pop = 1.0 + 0.25 * clamp01(trickFlash / 100.0);
			var ms = Math.round(84.0 * sc * pop);
			trickMultTf.visible = true;
			trickMultTf.text = "×" + trickMult;
			placeVice(trickMultTf, fViceItalic, TextFormatAlign.RIGHT, right - 280.0 * sc, top + bh * 0.5 - ms * 0.80, 270.0 * sc, ms, 0xFFFFFF);
			var y = top + bh + 10.0 * sc;
			var tw = 230.0 * sc;
			var th = 60.0 * sc;
			var tsk = 16.0 * sc;
			g.lineStyle(ol, 0x0E0812, 1.0);
			g.beginFill(0xFF3D8B, 1.0);
			fillPoly(g, [right - tw + tsk, y, right, y, right - tsk, y + th, right - tw, y + th]);
			g.endFill();
			g.lineStyle();
			trickScoreTf.visible = true;
			trickScoreTf.text = commas(trickScore);
			var ss = Math.round(42.0 * sc);
			placeVice(trickScoreTf, fViceItalic, TextFormatAlign.CENTER, right - tw, y + th * 0.5 - ss * 0.74, tw, ss, 0xFFFFFF);
		} else if (trickPhase == 2) {
			var t = clamp01(trickShow / 100.0);
			var alp = Math.min(1.0, t * 3.0);
			var gw = 300.0 * sc;
			var gh = 230.0 * sc;
			var gx = right - gw;
			var gsk = 26.0 * sc;
			var m = new Matrix();
			m.createGradientBox(gw, gh, Math.PI / 2, gx, top);
			g.lineStyle(ol, 0x0E0812, alp);
			g.beginGradientFill(GradientType.LINEAR, [0x7A2BD9, 0xFF3D8B], [alp, alp], [0, 255], m);
			fillPoly(g, [gx + gsk, top, right, top, right - gsk, top + gh, gx, top + gh]);
			g.endFill();
			g.lineStyle();
			var ms = Math.round(110.0 * sc);
			trickMultTf.visible = true;
			trickMultTf.text = "×" + trickMult;
			placeVice(trickMultTf, fViceItalic, TextFormatAlign.CENTER, gx, top + 14.0 * sc, gw, ms, 0xFFFFFF, alp);
			var cs = Math.round(44.0 * sc);
			trickComboTf.visible = true;
			trickComboTf.text = "COMBO";
			placeVice(trickComboTf, fViceItalic, TextFormatAlign.CENTER, gx, top + gh - cs * 1.75, gw, cs, 0xFFFFFF, alp);
			var y = top + gh + 14.0 * sc;
			var tw = 300.0 * sc;
			var th = 64.0 * sc;
			g.beginFill(0xFF3D8B, alp);
			fillPoly(g, [right - tw + 20.0 * sc, y, right, y + 6.0 * sc, right - 20.0 * sc, y + th, right - tw, y + th - 6.0 * sc]);
			g.endFill();
			var ss = Math.round(46.0 * sc);
			trickScoreTf.visible = true;
			trickScoreTf.text = "+" + commas(trickScore);
			placeVice(trickScoreTf, fViceItalic, TextFormatAlign.CENTER, right - tw, y + th * 0.5 - ss * 0.74, tw, ss, 0xFFFFFF, alp);
		} else if (trickPhase == 3) {
			var t = clamp01(trickShow / 100.0);
			var alp = Math.min(1.0, t * 3.0);
			var tilt = 34.0 * sc;
			g.lineStyle(ol, 0x0E0812, alp);
			g.beginFill(0x8A8F98, alp);
			fillPoly(g, [bx + sk, top + tilt, right, top, right - sk, top + bh, bx, top + bh + tilt]);
			g.endFill();
			g.lineStyle();
			var cs = Math.round(60.0 * sc);
			trickComboTf.visible = true;
			trickComboTf.text = "BAILED";
			placeVice(trickComboTf, fViceItalic, TextFormatAlign.CENTER, bx, top + bh * 0.5 + tilt * 0.5 - cs * 0.74, bw, cs, 0xFFFFFF, alp);
			var y = top + bh + tilt + 22.0 * sc;
			var ss = Math.round(42.0 * sc);
			trickScoreTf.visible = true;
			trickScoreTf.text = commas(trickScore);
			placeVice(trickScoreTf, fViceItalic, TextFormatAlign.RIGHT, right - 300.0 * sc, y, 300.0 * sc - sk, ss, 0xB8BCC4, alp);
			var sw = trickScoreTf.textWidth + 16.0 * sc;
			g.lineStyle(Math.max(2.0, 6.0 * sc), 0xFF3D8B, alp);
			g.moveTo(right - sk - sw, y + ss * 0.95);
			g.lineTo(right - sk + 8.0 * sc, y + ss * 0.55);
			g.lineStyle();
		}
	}

	/** A slanted bar (parallelogram), filled, no outline. */
	function slant(g:Graphics, x:Float, y:Float, bw:Float, bh:Float, sk:Float, color:Int, alpha:Float) {
		g.beginFill(color, alpha);
		fillPoly(g, [x + sk, y, x + bw, y, x + bw - sk, y + bh, x, y + bh]);
		g.endFill();
	}

	/** A closed polygon from flat x,y pairs, inside the current fill. */
	static function fillPoly(g:Graphics, pts:Array<Float>) {
		g.moveTo(pts[0], pts[1]);
		var i = 2;
		while (i < pts.length) {
			g.lineTo(pts[i], pts[i + 1]);
			i += 2;
		}
		g.lineTo(pts[0], pts[1]);
	}

	static function commas(n:Int):String {
		var s = Std.string(n < 0 ? -n : n);
		var out = "";
		while (s.length > 3) {
			out = "," + s.substr(s.length - 3) + out;
			s = s.substr(0, s.length - 3);
		}
		return (n < 0 ? "-" : "") + s + out;
	}

	static function pint(p:Array<String>, i:Int):Int {
		if (p.length <= i) return 0;
		var v = Std.parseInt(p[i]);
		return v == null ? 0 : v;
	}

	/** The props' geometry (Rust overlay.rs props_text): tan, radius, blades, ducted, broken
		bits, the drone's right, forward and up axes, the frame's centre, the four hubs. */
	var propsPhase = "init";

	public function fpv_props(on:Bool, geometry:String):String {
		propsPhase = "enter";
		try {
			if (geometry == null) geometry = "";
			propsPhase = "dispatch";
			return fpv_props_inner(on, geometry);
		} catch (e:Dynamic) {
			var id = "";
			var msg = "";
			try { id = Std.string(Reflect.field(e, "errorID")); } catch (_:Dynamic) {}
			try { msg = Std.string(Reflect.field(e, "message")); } catch (_:Dynamic) {}
			return "err[" + propsPhase + "]: " + Std.string(e) + " #" + id + " " + msg;
		}
	}

	function fpv_props_inner(on:Bool, geometry:String):String {
		propsPhase = "cmp_navoff";
		if (geometry == "nav:off") {
			navOn = false;
			navRadarOn = false;
			navTopBar = false;
			propsPhase = "navoff_sticks"; drawSticks();
			propsPhase = "navoff_nav"; drawNav();
			propsPhase = "navoff_apply"; apply();
			return "ok";
		}
		propsPhase = "cmp_nav";
		if (geometry.substr(0, 4) == "nav:") {
			propsPhase = "nav_parse";
			var p = geometry.substr(4).split(",");
			navOn = on;
			navRadarOn = p.length > 0 && p[0] == "1";
			navTopBar = navRadarOn;
			navHdg = p.length > 1 ? Std.parseFloat(p[1]) : 0.0;
			navHomeDeg = p.length > 2 ? Std.parseFloat(p[2]) : 0.0;
			navHomeDist = p.length > 3 ? Std.parseFloat(p[3]) : 0.0;
			navWpOn = p.length > 4 && p[4] == "1";
			navWpDeg = p.length > 5 ? Std.parseFloat(p[5]) : 0.0;
			navWpDist = p.length > 6 ? Std.parseFloat(p[6]) : 0.0;
			navPmMode = pint(p, 7);
			navPmU = p.length > 8 ? Std.parseFloat(p[8]) : 0.5;
			navPmV = p.length > 9 ? Std.parseFloat(p[9]) : 0.5;
			navPmDist = p.length > 10 ? Std.parseFloat(p[10]) : 0.0;
			navRth = pint(p, 11);
			if (Math.isNaN(navHdg)) navHdg = 0.0;
			if (Math.isNaN(navHomeDeg)) navHomeDeg = 0.0;
			if (Math.isNaN(navHomeDist)) navHomeDist = 0.0;
			if (Math.isNaN(navWpDeg)) navWpDeg = 0.0;
			if (Math.isNaN(navWpDist)) navWpDist = 0.0;
			if (Math.isNaN(navPmU)) navPmU = 0.5;
			if (Math.isNaN(navPmV)) navPmV = 0.5;
			if (Math.isNaN(navPmDist)) navPmDist = 0.0;
			propsPhase = "nav_sticks"; drawSticks();
			propsPhase = "nav_draw"; drawNav();
			propsPhase = "nav_apply"; apply();
			return "ok";
		}
		if (geometry == "trick:off") {
			trickOn = false;
			propsPhase = "trickoff_draw"; drawTricks();
			propsPhase = "trickoff_apply"; apply();
			return "ok";
		}
		if (geometry.substr(0, 6) == "trick:") {
			propsPhase = "trick_parse";
			var p = geometry.substr(6).split("|");
			trickOn = on;
			trickPhase = pint(p, 0);
			trickMult = pint(p, 1);
			trickScore = pint(p, 2);
			trickTimer = pint(p, 3);
			trickChain = p.length > 4 ? p[4] : "";
			trickNewest = p.length > 5 ? p[5] : "";
			trickFlash = pint(p, 6);
			trickSession = pint(p, 7);
			trickBest = pint(p, 8);
			trickShow = pint(p, 9);
			trickSessionAlpha = pint(p, 10);
			trickOlder = pint(p, 11);
			trickUrl = p.length > 12 ? p[12] : "";
			propsPhase = "trick_draw"; drawTricks();
			propsPhase = "trick_apply"; apply();
			return "ok";
		}
		if (geometry.substr(0, 7) == "guides:") {
			return setGuides(geometry.substr(7));
		}
		if (geometry == "crosshair:on" || geometry == "crosshair:off") {
			crosshairOn = (geometry == "crosshair:on");
			propsPhase = "xh_a1"; if (a1 != null) a1.setCrosshair(crosshairOn);
			propsPhase = "xh_draw"; drawCrosshair();
			propsPhase = "xh_apply"; apply();
			return "ok";
		}
		if (geometry == "sticks:off") {
			sticksOn = false;
			propsPhase = "sticksoff_draw"; drawSticks();
			propsPhase = "sticksoff_apply"; apply();
			return "ok";
		}
		if (geometry.substr(0, 10) == "sticks:on,") {
			propsPhase = "sticks_parse";
			var p = geometry.substr(10).split(",");
			for (i in 0...4) {
				var v = i < p.length ? Std.parseFloat(p[i]) : 0.0;
				stAx[i] = Math.isNaN(v) ? 0.0 : v;
			}
			sticksOn = true;
			propsPhase = "sticks_draw"; drawSticks();
			propsPhase = "sticks_apply"; apply();
			return "ok";
		}
		// "rpm:a,b,c,d": only the props' rpm (the movie's root takes no more than its first
		// functions: a further one is refused with a ReferenceError)
		if (geometry.substr(0, 4) == "rpm:") {
			var r = geometry.substr(4).split(",");
			for (i in 0...4) pRpm[i] = i < r.length ? Std.parseFloat(r[i]) : 0.0;
			return propErr == "" ? "ok" : "draw error: " + propErr;
		}
		var v:Array<Float> = [];
		for (s in geometry.split(",")) v.push(Std.parseFloat(s));
		if (on && v.length >= 29) {
			pTan = v[0] > 0.01 ? v[0] : 1.0;
			pR = v[1];
			pBlades = Std.int(v[2]);
			pDucted = v[3] != 0;
			pBroken = Std.int(v[4]);
			for (i in 0...9) pAx[i] = v[5 + i];
			for (i in 0...3) pC[i] = v[14 + i];
			for (i in 0...12) pHub[i] = v[17 + i];
			rimOuter = 0.0;
			if (pDucted && v.length >= 33 && v[29] > v[30] && v[30] > pR && v[31] > 0 && v[32] > 0) {
				rimOuter = v[29];
				rimInner = v[30];
				rimTop = v[31];
				rimDepth = v[32];
			}
			if (!pPosed) {
				// at rest the props stand as mirror images left and right, like on a real quad
				pPosed = true;
				for (m in 0...4) {
					var right = pHub[m * 3] * pAx[0] + pHub[m * 3 + 1] * pAx[1] + pHub[m * 3 + 2] * pAx[2] > 0;
					pDir[m] = right ? -1 : 1;
					pPhase[m] = right ? 0.35 : Math.PI - 0.35;
				}
			}
		}
		propsOn = on && v.length >= 29;
		try {
			drawProps();
		} catch (e:Dynamic) {
			propErr = Std.string(e);
			return "draw error: " + propErr;
		}
		apply();
		return w + "x" + h + (diag != "" ? " registration: " + diag : "") + (propErr != "" ? " draw: " + propErr : "");
	}

	/** Each prop's rpm (+ turns from the drone's right toward its forward). */
	public function fpv_prop_rpm(a:Float, b:Float, c:Float, d:Float):String {
		pRpm[0] = a;
		pRpm[1] = b;
		pRpm[2] = c;
		pRpm[3] = d;
		return propErr == "" ? "ok" : "draw error: " + propErr;
	}
}

class Osd {
	static function failed(a:Bool, b:Bool):String {
		var root:Dynamic = flash.Lib.current;
		return root.fpv_error;
	}

	static function main() {
		var st = flash.Lib.current.stage;
		if (st != null) {
			st.scaleMode = StageScaleMode.NO_SCALE;
			st.align = StageAlign.TOP_LEFT;
		}
		var root:Dynamic = flash.Lib.current;
		var o:Overlay = null;
		try {
			o = new Overlay();
		} catch (e:Dynamic) {
			// the mod logs what fpv_style answers: this says why the overlay is missing
			root.fpv_error = "the overlay failed to start: " + Std.string(e);
			root.fpv_style = Osd.failed;
			#if (menu_preview || menu_radio_preview)
			var errTf = new TextField();
			errTf.width = 1200; errTf.height = 600;
			errTf.defaultTextFormat = new TextFormat("_sans", 24, 0xFF4444);
			errTf.text = root.fpv_error;
			root.addChild(errTf);
			#end
			return;
		}
		root.addChild(o);
		// each on its own, so one the player refuses can't take the others with it; what went
		// wrong is in fpv_diag, which fpv_props' answer carries to the mod's log
		var diag = "";
		var names = ["fpv_style", "fpv_grid", "fpv_osd", "fpv_menu", "fpv_video", "fpv_signal", "fpv_props", "fpv_notice"];
		var fns:Array<Dynamic> = [o.fpv_style, o.fpv_grid, o.fpv_osd, o.fpv_menu, o.fpv_video, o.fpv_signal, o.fpv_props, o.fpv_notice];
		for (i in 0...names.length) {
			try {
				Reflect.setField(root, names[i], fns[i]);
			} catch (e:Dynamic) {
				diag += names[i] + ": " + Std.string(e) + "; ";
			}
		}
		o.diag = diag;
		#if osd_preview
		// the Freestyler 5" at a 100 degree vertical field of view, the camera tilted up 25 degrees
		o.fpv_props(true, "1.1918,0.0648,3,0,0,1,0,0,0,-0.4226,0.9063,0,0.9063,0.4226,0,-0.0372,-0.0493,0.0795,-0.0282,0.0249,-0.0795,-0.0282,0.0249,0.0795,0.0390,-0.1192,-0.0795,0.0390,-0.1192");
		o.fpv_prop_rpm(0, 0, 0, 0);
		o.fpv_menu(true, "Drone\tFreestyler\nVideo\tAnalog\nOSD\tBetaflight", 1, "Help text here.");
		#elseif dji_avata2_preview
		o.fpv_style(true, true);
		o.fpv_osd(true, "dji", "avata2\tN\t55m\t2m/s\t40m\t2m/s\t3m\t80\t0\t80\t15'30\"\t4\t4\t24\tok\t20\t75%\t10\t\t15min\t10min\tL", "You can move the cursor to highlight icons, or change settings in Menu\twarn\tAircraft not connected to DJI Fly");
		#elseif dji_nogps_preview
		o.fpv_style(true, true);
		o.fpv_osd(true, "dji", "avata2\tM\t0.0m\t0.0m/s\t- - m\t0.0m/s\t\t14\t2\t14\t00'00\"\t0\t4\t23\toff\t0\t100%\t25\t01:24\t\t\t", "\tcrit\tESC error");
		#elseif dji_o4_preview
		o.fpv_style(true, true);
		o.fpv_osd(true, "dji", "o4\tM\t18m\t2.0m/s\t120m\t65.0km/h\t\t23.8V\t0\t80\t\t0\t4\t37\tok\t0\t100%\t25\t\t\t\t", "\twarn\tLow RC signal");
		#elseif menu_preview
		o.fpv_style(true, true);
		var p = "HDR\t1\tkb\tDJI Avata 2\tReady to fly\tAcro\tDJI Avata 2\t25° · FOV 110°\tDigital 16:9\tDJI RC3\t1\t70\t670\t0\t0\t25\t110\t1\t0\t0.15\t-0.1\t0.3\t-0.25\t3\t1\tavata2|377 g|4S 1100mAh|1404 3800kV|3-blade ducted|HDZero Nano 90|Digital\n"
			+ "ROW\tchk\tDJI Avata 2\t1\n"
			+ "ROW\tchk\tFreestyler (5\" 6S)\t0\n"
			+ "ROW\tchk\tPropEater (5\" Racer)\t0\n"
			+ "ROW\tchk\tBetaFPV Air65 II\t0\n"
			+ "ROW\tchk\tMeteor 75 Pro\t0\n"
			+ "ROW\tchk\tNomade 7\"\t0";
		o.fpv_menu(true, p, 0, "Select drone preset");
		#elseif menu_radio_preview
		o.fpv_style(true, true);
		var p = "HDR\t5\tkb\tDJI Avata 2\tReady to fly\tAcro\tDJI Avata 2\t25° · FOV 110°\tDigital 16:9\tDJI RC3\t1\t70\t670\t0\t0\t25\t110\t1\t0\t0.42\t0.25\t0.18\t-0.35\t65\t1\tavata2|377 g|4S 1100mAh|1404 3800kV|3-blade ducted|HDZero Nano 90|Digital\n"
			+ "ROW\tact\tRun radio setup (F4)\tReady\n"
			+ "ROW\tact\tBetaflight Configurator\tOpen in browser\n"
			+ "ROW\tval\tRC3 mode switch\tS / M / N live";
		o.fpv_menu(true, p, 0, "Move your sticks and flip switches, or press Enter for full F4 wizard");
		#end
	}
}
