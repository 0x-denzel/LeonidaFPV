// 1:1 Antigravity A1 Vision Goggles OSD renderer ported from DeraFPV/Content/StreamOverlays/antigravity-a1-osd.
// Built as a self-contained Sprite inside Osd.hx's stage hierarchy with strict 1:1 (1080x1080) scaling.

import flash.display.GradientType;
import flash.display.Graphics;
import flash.display.Shape;
import flash.display.Sprite;
import flash.filters.GlowFilter;
import flash.geom.Matrix;
import flash.text.Font;
import flash.text.TextField;
import flash.text.TextFieldAutoSize;
import flash.text.TextFormat;
import flash.text.TextFormatAlign;

@:font("ChakraPetch-Bold.ttf", " -~°×·—'\"%:+-/")
class ChakraPetchBoldFont extends Font {}

@:font("ChakraPetch-BoldItalic.ttf", " -~°×·—'\"%:+-/")
class ChakraPetchBoldItalicFont extends Font {}

class AntigravityOsd extends Sprite {
	static inline var COL_WHITE = 0xFFFFFF;
	static inline var COL_GREEN = 0x38D66B;
	static inline var COL_YELLOW = 0xFFDE1F;
	static inline var COL_AMBER = 0xEEB128;
	static inline var COL_HOME = 0xFFAE2B;
	static inline var COL_RED = 0xE25A58;
	static inline var COL_CRIT = 0xEA544A;
	static inline var COL_CRIT_BAR = 0xD92D20;
	static inline var COL_SPORT = 0xF04438;
	static inline var COL_GRAY = 0x9CA3AF;
	static inline var COL_CYAN = 0x2CE4F4;
	static inline var COL_OA_RED = 0xFF4B42;

	var fCpB:String;
	var fCpBi:String;
	var fBody:String;
	var textShadow:Array<flash.filters.BitmapFilter>;

	var bx:Float = 0;
	var by:Float = 0;
	var bw:Float = 0;
	var bh:Float = 0;
	var ox:Float = 0;
	var oy:Float = 0;
	var side:Float = 1080;
	var sc:Float = 1.0;

	var lastPayload:String = "";
	var lastAlerts:String = "";
	var dirty:Bool = true;

	// Parsed telemetry state
	var isFpv:Bool = false;
	var flightMode:String = "N";
	var altStr:String = "110m";
	var vsStr:String = "3.0m/s";
	var distStr:String = "543m";
	var hsStr:String = "8.0m/s";
	var downwardStr:String = "";
	var downwardCrit:Bool = false;
	var battPct:Int = 65;
	var battState:Int = 0;
	var flightTimeStr:String = "08'36\"";
	var gripPctStr:String = "96%";
	var gogglesPctStr:String = "94%";
	var rcLevel:Int = 4;
	var hdLevel:Int = 4;
	var gnssCount:Int = 29;
	var oaState:String = "ok";
	var recStr:String = "";
	var stoAcStr:String = "1h59min";
	var stoGogStr:String = "1h32min";
	var camResStr:String = "8K/30";
	var camExpStr:String = "A";
	var camEvStr:String = "+0.0";
	var camWbStr:String = "6500K";
	var hdgDeg:Float = 0;
	var homeDeg:Float = 0;
	var homeDist:Float = 0;
	var rollDeg:Float = 0;
	var pitchDeg:Float = 0;
	var homeStr:String = "";
	var zoomStr:String = "";

	// Parsed alert state
	var statusState:String = "ok";
	var statusText:String = "IN FLIGHT";
	var infoText:String = "";
	var cautionText:String = "";
	var critText:String = "";
	var toastKind:String = "";
	var toastText:String = "";

	// Main static/unrotated layer + rotated pivot containers (Scaleform requires embedFonts for rotated TextFields)
	var gfx:Shape;
	var tfStatus:TextField;
	var tfRecAc:TextField;
	var tfRecGog:TextField;
	var tfCamRes:TextField;
	var tfCamExp:TextField;
	var tfCamEv:TextField;
	var tfCamWb:TextField;
	var tfZoom:TextField;
	var tfDownward:TextField;
	var tfRadarN:TextField;
	var tfRadarH:TextField;
	var tfNotifInfo:TextField;
	var tfNotifCaution:TextField;
	var tfNotifCrit:TextField;
	var tfToast:TextField;

	// #4 FPV Artificial Horizon pivot
	var horizonSp:Sprite;
	var horizonGfx:Shape;

	// #5 Storage above Left Wing (-1.41 deg)
	var spStorage:Sprite;
	var gfxStorage:Shape;
	var tfStoAc:TextField;
	var tfStoGog:TextField;

	// #6 AC Battery + Flight Time (-6.17 deg)
	var spAcBatt:Sprite;
	var gfxAcBatt:Shape;
	var tfFlightTime:TextField;
	var tfBattPct:TextField;

	// #7/#8 Grip + Goggles Battery (-5.91 deg)
	var spSubBatt:Sprite;
	var gfxSubBatt:Shape;
	var tfGripBatt:TextField;
	var tfGogBatt:TextField;

	// #11 Mode Bracket (+7.4 deg)
	var spMode:Sprite;
	var gfxMode:Shape;
	var tfMode:TextField;

	// #12 Right Wing Telemetry Line 1 (+7.77 deg) & Line 2 (+6.84 deg)
	var spTelem1:Sprite;
	var tfDKey:TextField;
	var tfDVal:TextField;
	var tfHs:TextField;
	var spTelem2:Sprite;
	var tfHKey:TextField;
	var tfHVal:TextField;
	var tfVs:TextField;

	// #13 Above Right Wing Signals (+2.0 deg)
	var spSignals:Sprite;
	var gfxSignals:Shape;
	var tfGnss:TextField;

	public function new(bodyFont:String) {
		super();
		Font.registerFont(ChakraPetchBoldFont);
		Font.registerFont(ChakraPetchBoldItalicFont);
		fCpB = new ChakraPetchBoldFont().fontName;
		fCpBi = new ChakraPetchBoldItalicFont().fontName;
		fBody = bodyFont;

		textShadow = [new GlowFilter(0x000000, 0.85, 2.6, 2.6, 3.0, 1)];

		gfx = new Shape();
		addChild(gfx);

		horizonSp = new Sprite();
		horizonGfx = new Shape();
		horizonSp.addChild(horizonGfx);
		addChild(horizonSp);

		tfStatus = makeTf(this, textShadow);
		tfRecAc = makeTf(this, null);
		tfRecGog = makeTf(this, null);
		tfCamRes = makeTf(this, textShadow);
		tfCamExp = makeTf(this, textShadow);
		tfCamEv = makeTf(this, textShadow);
		tfCamWb = makeTf(this, textShadow);
		tfZoom = makeTf(this, textShadow);
		tfDownward = makeTf(this, textShadow);
		tfRadarN = makeTf(this, textShadow);
		tfRadarH = makeTf(this, null);

		tfNotifInfo = makeTf(this, null, true);
		tfNotifCaution = makeTf(this, null, true);
		tfNotifCrit = makeTf(this, null, true);
		tfToast = makeTf(this, null);

		spStorage = new Sprite(); addChild(spStorage);
		gfxStorage = new Shape(); spStorage.addChild(gfxStorage);
		tfStoAc = makeTf(spStorage, textShadow);
		tfStoGog = makeTf(spStorage, textShadow);

		spAcBatt = new Sprite(); addChild(spAcBatt);
		gfxAcBatt = new Shape(); spAcBatt.addChild(gfxAcBatt);
		tfFlightTime = makeTf(spAcBatt, textShadow);
		tfBattPct = makeTf(spAcBatt, textShadow);

		spSubBatt = new Sprite(); addChild(spSubBatt);
		gfxSubBatt = new Shape(); spSubBatt.addChild(gfxSubBatt);
		tfGripBatt = makeTf(spSubBatt, textShadow);
		tfGogBatt = makeTf(spSubBatt, textShadow);

		spMode = new Sprite(); addChild(spMode);
		gfxMode = new Shape(); spMode.addChild(gfxMode);
		tfMode = makeTf(spMode, textShadow);

		spTelem1 = new Sprite(); addChild(spTelem1);
		tfDKey = makeTf(spTelem1, textShadow);
		tfDVal = makeTf(spTelem1, textShadow);
		tfHs = makeTf(spTelem1, textShadow);

		spTelem2 = new Sprite(); addChild(spTelem2);
		tfHKey = makeTf(spTelem2, textShadow);
		tfHVal = makeTf(spTelem2, textShadow);
		tfVs = makeTf(spTelem2, textShadow);

		spSignals = new Sprite(); addChild(spSignals);
		gfxSignals = new Shape(); spSignals.addChild(gfxSignals);
		tfGnss = makeTf(spSignals, textShadow);
	}

	function makeTf(parent:Sprite, flt:Array<flash.filters.BitmapFilter>, multi:Bool = false):TextField {
		var t = new TextField();
		t.embedFonts = true;
		t.selectable = false;
		t.wordWrap = multi;
		t.multiline = multi;
		t.autoSize = TextFieldAutoSize.LEFT;
		if (flt != null) t.filters = flt;
		parent.addChild(t);
		return t;
	}

	function setText(t:TextField, txt:String, font:String, px:Float, color:Int, alpha:Float = 1.0, align:TextFormatAlign = null, fixedW:Float = 0.0) {
		var sz = Math.max(8, Math.round(px));
		t.visible = true;
		t.alpha = alpha;
		if (align == TextFormatAlign.CENTER || align == TextFormatAlign.RIGHT || fixedW > 0.0) {
			t.autoSize = TextFieldAutoSize.NONE;
			if (fixedW > 0.0) t.width = fixedW;
			t.height = sz * 1.5;
		} else {
			t.autoSize = TextFieldAutoSize.LEFT;
		}
		var fmt = new TextFormat(font, sz, color, null, null, null, null, null, align);
		if (t.multiline) fmt.leading = -Math.round(sz * 0.25);
		t.defaultTextFormat = fmt;
		t.text = txt;
		t.setTextFormat(fmt);
	}

	var crosshairOn:Bool = true;

	public function setCrosshair(on:Bool) {
		if (crosshairOn == on) return;
		crosshairOn = on;
		dirty = true;
		redraw();
	}

	public function setBox(x:Float, y:Float, w:Float, h:Float) {
		if (x == bx && y == by && w == bw && h == bh) return;
		bx = x;
		by = y;
		bw = w;
		bh = h;
		side = Math.min(bw, bh);
		sc = side / 1080.0;
		ox = bx + (bw - side) * 0.5;
		oy = by + (bh - side) * 0.5;
		dirty = true;
		redraw();
	}

	public function updateState(payload:String, alerts:String) {
		if (payload == lastPayload && alerts == lastAlerts && !dirty) return;
		lastPayload = payload;
		lastAlerts = alerts;
		parsePayload(payload, alerts);
		dirty = false;
		redraw();
	}

	function parsePayload(payload:String, alerts:String) {
		var p = payload.split("\t");
		if (p.length >= 27) {
			isFpv = (p[0] == "fpv");
			flightMode = p[1];
			altStr = p[2];
			vsStr = p[3];
			distStr = p[4];
			hsStr = p[5];
			downwardStr = p[6];
			downwardCrit = (p[7] == "1");
			var bp = Std.parseInt(p[8]);
			battPct = bp == null ? 65 : bp;
			var bs = Std.parseInt(p[9]);
			battState = bs == null ? 0 : bs;
			flightTimeStr = p[10];
			gripPctStr = p[11];
			gogglesPctStr = p[12];
			var rl = Std.parseInt(p[13]);
			rcLevel = rl == null ? 4 : rl;
			var hl = Std.parseInt(p[14]);
			hdLevel = hl == null ? 4 : hl;
			var gn = Std.parseInt(p[15]);
			gnssCount = gn == null ? 0 : gn;
			oaState = p[16];
			recStr = p[17];
			stoAcStr = p[18];
			stoGogStr = p[19];
			camResStr = p[20];
			camExpStr = p[21];
			camEvStr = p[22];
			camWbStr = p[23];

			var navP = p[24].split(",");
			hdgDeg = navP.length > 0 ? pf(navP[0]) : 0.0;
			homeDeg = navP.length > 1 ? pf(navP[1]) : 0.0;
			homeDist = navP.length > 2 ? pf(navP[2]) : 0.0;

			var attP = p[25].split(",");
			rollDeg = attP.length > 0 ? pf(attP[0]) : 0.0;
			pitchDeg = attP.length > 1 ? pf(attP[1]) : 0.0;

			homeStr = p[26];
			zoomStr = p.length > 27 ? p[27] : "";
		}

		var a = alerts.split("\t");
		statusState = a.length > 0 && a[0] != "" ? a[0] : "ok";
		statusText = a.length > 1 && a[1] != "" ? a[1] : "IN FLIGHT";
		infoText = a.length > 2 ? a[2] : "";
		cautionText = a.length > 3 ? a[3] : "";
		critText = a.length > 4 ? a[4] : "";
		toastKind = a.length > 5 ? a[5] : "";
		toastText = a.length > 6 ? a[6] : "";
	}

	static inline function pf(s:String):Float {
		var v = Std.parseFloat(s);
		return Math.isNaN(v) ? 0.0 : v;
	}

	inline function s(px:Float):Float return px * sc;
	inline function ax(px:Float):Float return ox + px * sc;
	inline function ay(px:Float):Float return oy + px * sc;

	function hideAll() {
		for (t in [
			tfStatus, tfRecAc, tfRecGog, tfCamRes, tfCamExp, tfCamEv, tfCamWb, tfZoom,
			tfDownward, tfRadarN, tfRadarH, tfNotifInfo, tfNotifCaution, tfNotifCrit, tfToast,
			tfStoAc, tfStoGog, tfFlightTime, tfBattPct, tfGripBatt, tfGogBatt,
			tfMode, tfDKey, tfDVal, tfHs, tfHKey, tfHVal, tfVs, tfGnss
		]) {
			t.visible = false;
		}
		horizonSp.visible = false;
	}

	static function drawPolyPts(g:Graphics, pts:Array<Float>, sx:Float, sy:Float, tx:Float, ty:Float) {
		if (pts.length < 6) return;
		g.moveTo(tx + pts[0] * sx, ty + pts[1] * sy);
		var i = 2;
		while (i < pts.length) {
			g.lineTo(tx + pts[i] * sx, ty + pts[i + 1] * sy);
			i += 2;
		}
		g.lineTo(tx + pts[0] * sx, ty + pts[1] * sy);
	}

	/** Converts an open polyline into a stroke-free ribbon polygon of width `halfW * 2` and fills
		it with a linear gradient so outer wingtips and inner corners fade smoothly to alpha 0. */
	static function drawFadedRibbon(
		g:Graphics, pts:Array<Float>, sx:Float, sy:Float, tx:Float, ty:Float, halfW:Float,
		colors:Array<UInt>, alphas:Array<Float>, ratios:Array<Int>,
		gx0:Float, gy0:Float, gx1:Float, gy1:Float
	) {
		var n = Std.int(pts.length / 2);
		if (n < 2) return;
		var x:Array<Float> = [];
		var y:Array<Float> = [];
		for (i in 0...n) {
			x.push(tx + pts[i * 2] * sx);
			y.push(ty + pts[i * 2 + 1] * sy);
		}
		var nx:Array<Float> = [];
		var ny:Array<Float> = [];
		for (i in 0...(n - 1)) {
			var dx = x[i + 1] - x[i];
			var dy = y[i + 1] - y[i];
			var len = Math.sqrt(dx * dx + dy * dy);
			if (len < 1e-4) {
				nx.push(0); ny.push(-1);
			} else {
				nx.push(-dy / len); ny.push(dx / len);
			}
		}
		var vx:Array<Float> = [];
		var vy:Array<Float> = [];
		for (i in 0...n) {
			var ux = 0.0, uy = 0.0;
			if (i == 0) {
				ux = nx[0]; uy = ny[0];
			} else if (i == n - 1) {
				ux = nx[n - 2]; uy = ny[n - 2];
			} else {
				ux = nx[i - 1] + nx[i];
				uy = ny[i - 1] + ny[i];
				var l = Math.sqrt(ux * ux + uy * uy);
				if (l < 1e-4) {
					ux = nx[i]; uy = ny[i];
				} else {
					var dot = (ux / l) * nx[i] + (uy / l) * ny[i];
					var mLen = dot > 0.35 ? 1.0 / dot : 1.0;
					ux = (ux / l) * mLen;
					uy = (uy / l) * mLen;
				}
			}
			vx.push(ux * halfW);
			vy.push(uy * halfW);
		}

		var dx = (gx1 - gx0) * sx;
		var dy = (gy1 - gy0) * sy;
		var gLen = Math.sqrt(dx * dx + dy * dy);
		var ang = Math.atan2(dy, dx);
		var m = new Matrix();
		m.createGradientBox(Math.max(1.0, gLen), Math.max(1.0, gLen), ang, tx + gx0 * sx, ty + gy0 * sy);
		// Shift gradient box center so rotation pivots cleanly at midpoint of (gx0, gy0)-(gx1, gy1)
		var mx = tx + (gx0 + gx1) * 0.5 * sx;
		var my = ty + (gy0 + gy1) * 0.5 * sy;
		m.identity();
		m.scale(Math.max(1.0, gLen) / 1638.4, Math.max(1.0, gLen) / 1638.4);
		m.rotate(ang);
		m.translate(mx, my);

		g.beginGradientFill(GradientType.LINEAR, colors, alphas, ratios, m);
		g.moveTo(x[0] + vx[0], y[0] + vy[0]);
		for (i in 1...n) g.lineTo(x[i] + vx[i], y[i] + vy[i]);
		var j = n - 1;
		while (j >= 0) {
			g.lineTo(x[j] - vx[j], y[j] - vy[j]);
			j--;
		}
		g.lineTo(x[0] + vx[0], y[0] + vy[0]);
		g.endFill();
	}

	static function linearMatrix(x0:Float, y0:Float, x1:Float, y1:Float):Matrix {
		var dx = x1 - x0;
		var dy = y1 - y0;
		var len = Math.max(1.0, Math.sqrt(dx * dx + dy * dy));
		var ang = Math.atan2(dy, dx);
		var m = new Matrix();
		m.scale(len / 1638.4, len / 1638.4);
		m.rotate(ang);
		m.translate((x0 + x1) * 0.5, (y0 + y1) * 0.5);
		return m;
	}

	static function radialMatrix(cx:Float, cy:Float, rx:Float, ry:Float):Matrix {
		var m = new Matrix();
		m.scale(Math.max(1.0, rx) / 819.2, Math.max(1.0, ry) / 819.2);
		m.translate(cx, cy);
		return m;
	}

	function redraw() {
		var g = gfx.graphics;
		g.clear();
		gfxStorage.graphics.clear();
		gfxAcBatt.graphics.clear();
		gfxSubBatt.graphics.clear();
		gfxMode.graphics.clear();
		gfxSignals.graphics.clear();
		horizonGfx.graphics.clear();
		hideAll();
		if (bw <= 10 || bh <= 10) return;

		drawStatusBar(g);
		if (recStr != "") drawRecPills(g);
		drawCameraParams(g);
		if (homeStr != "") drawHomePoint(g);
		drawNavAndHorizon(g);
		drawCockpitWings(g);
		drawLeftWingContent();
		drawRightWingContent();
		drawRadarAndDownward(g);
		drawNotifications(g);
	}

	// ---- #1 Top Flight Status Bar (452 x 48 centered at y=130 in 1080x1080) --------------------
	function drawStatusBar(g:Graphics) {
		var tx = ax(314.0);
		var ty = ay(114.0);
		var sx = s(452.0 / 397.0);
		var sy = s(48.0 / 42.0);
		var isCrit = (statusState == "crit");
		var isWarn = (statusState == "warn");

		// Center radial backdrop
		var mRad = radialMatrix(tx + 198.5 * sx, ty + 21.0 * sy, 124.0 * sx, 23.0 * sy);
		var bgCols:Array<UInt> = isCrit ? [0x2C0D0C, 0x240B0A, 0x1C0808] : [0x101216, 0x14181E, 0x181C22];
		var bgAlps = isCrit ? [0.42, 0.18, 0.0] : [0.36, 0.16, 0.0];
		g.beginGradientFill(GradientType.RADIAL, bgCols, bgAlps, [0, 158, 255], mRad);
		drawPolyPts(g, [82.0,15.5, 106.53,2.02, 290.36,2.02, 315.0,15.5, 290.72,39.62, 106.53,39.62], sx, sy, tx, ty);
		g.endFill();

		// Upper metallic crown
		var mCrown = linearMatrix(tx + 90.0 * sx, ty, tx + 307.0 * sx, ty);
		var crownCols:Array<UInt> = isCrit ? [0xEA544A, 0xF2665C, 0xF2665C, 0xEA544A] : [0xD8D8D8, 0xF2F2F2, 0xF2F2F2, 0xD8D8D8];
		var crownAlps = isCrit ? [0.0, 0.92, 0.92, 0.0] : [0.0, 0.78, 0.78, 0.0];
		g.beginGradientFill(GradientType.LINEAR, crownCols, crownAlps, [0, 23, 232, 255], mCrown);
		drawPolyPts(g, [90.0,12.69, 106.17,0.125, 290.73,0.125, 306.89,12.69, 304.93,13.14, 290.36,2.02, 106.53,2.02, 91.97,13.14], sx, sy, tx, ty);
		g.endFill();

		// Lower ribbon wings
		var mRib = linearMatrix(tx, ty, tx + 397.0 * sx, ty);
		var ribCols:Array<UInt> = isCrit
			? [0xEA544A, 0xEA544A, 0xEA544A, 0xEA544A, 0xEA544A, 0xEA544A]
			: [0xC8C8C8, 0xDFDFDF, 0xF2F2F2, 0xF2F2F2, 0xDFDFDF, 0xC8C8C8];
		var ribAlps = isCrit ? [0.0, 0.56, 0.86, 0.86, 0.56, 0.0] : [0.0, 0.58, 0.82, 0.82, 0.58, 0.0];
		var ribRatios = isCrit ? [0, 26, 61, 194, 230, 255] : [0, 23, 61, 194, 232, 255];
		g.beginGradientFill(GradientType.LINEAR, ribCols, ribAlps, ribRatios, mRib);
		drawPolyPts(g, [
			0.02,5.74, 81.57,15.72, 106.53,39.62, 178.44,39.90, 180.10,37.41, 215.56,37.41, 217.12,39.90,
			290.72,39.62, 315.32,15.72, 396.88,5.74, 395.45,6.49, 373.79,10.06, 368.09,14.08, 364.31,14.08,
			368.78,10.73, 365.85,10.73, 359.14,15.37, 317.17,20.01, 291.10,41.28, 178.44,41.07, 105.49,41.07,
			79.72,20.01, 37.76,15.37, 31.04,10.73, 28.12,10.73, 32.58,14.08, 28.80,14.08, 23.11,10.06, 1.45,6.49
		], sx, sy, tx, ty);
		g.endFill();

		// Bottom center accent notch
		var accCol = isCrit ? COL_CRIT_BAR : (isWarn ? COL_YELLOW : COL_GREEN);
		g.beginFill(accCol, 1.0);
		drawPolyPts(g, [178.44,39.90, 180.10,37.41, 215.56,37.41, 217.12,39.90, 215.90,41.15, 179.70,41.15], sx, sy, tx, ty);
		g.endFill();

		setText(tfStatus, statusText, fCpB, s(16.0), COL_WHITE, 1.0, TextFormatAlign.CENTER, s(224.0));
		tfStatus.x = tx + s(452.0 - 224.0) * 0.5;
		tfStatus.y = ty + (s(48.0) - tfStatus.textHeight) * 0.44;
	}

	// ---- #2 Chamfered / Angled Recording Pills (Top Left) ---------------------------------------
	function drawChamferedPill(g:Graphics, x:Float, y:Float, w:Float, h:Float, bgCol:Int, bgAlp:Float) {
		var c1 = s(7.0);
		var c2 = s(2.0);
		var pts = [
			c1, 0.0,
			w - c2, 0.0,
			w, c2,
			w, h - c1,
			w - c1, h,
			c2, h,
			0.0, h - c2,
			0.0, c1
		];
		g.beginFill(0x000000, 0.36);
		drawPolyPts(g, pts, 1.0, 1.0, x + s(1.2), y + s(1.8));
		g.endFill();
		g.beginFill(bgCol, bgAlp);
		drawPolyPts(g, pts, 1.0, 1.0, x, y);
		g.endFill();
	}

	function drawRecPills(g:Graphics) {
		var px = ax(78.0);
		var py = ay(186.0);
		var ph = s(28.0);
		var gap = s(7.0);

		// Row 1: Aircraft recording dot + timer
		setText(tfRecAc, recStr, fCpB, s(17.0), COL_WHITE);
		var w1 = Math.max(s(104.0), s(11.0) + s(12.0) + s(8.0) + tfRecAc.textWidth + s(12.0));
		drawChamferedPill(g, px, py, w1, ph, COL_RED, 1.0);
		AntigravityIcons.draw(g, AntigravityIcons.REC_DOT, px + s(11.0), py + (ph - s(12.0)) * 0.5, s(12.0) / 40.0, COL_WHITE, 1.0, false);
		tfRecAc.x = px + s(11.0 + 12.0 + 8.0);
		tfRecAc.y = py + (ph - tfRecAc.textHeight) * 0.44;

		// Row 2: Vision Goggles DVR icon + timer
		var py2 = py + ph + gap;
		setText(tfRecGog, recStr, fCpB, s(17.0), COL_WHITE);
		var w2 = Math.max(s(104.0), s(11.0) + s(18.0) + s(8.0) + tfRecGog.textWidth + s(12.0));
		drawChamferedPill(g, px, py2, w2, ph, COL_RED, 1.0);
		AntigravityIcons.draw(g, AntigravityIcons.REC_GOGGLES, px + s(11.0), py2 + (ph - s(15.2)) * 0.5, s(18.0) / 40.0, COL_WHITE, 1.0, false);
		tfRecGog.x = px + s(11.0 + 18.0 + 8.0);
		tfRecGog.y = py2 + (ph - tfRecGog.textHeight) * 0.44;
	}

	// ---- #16 Camera Parameters (Top Right) -----------------------------------------------------
	function drawCamBadge(g:Graphics, x:Float, y:Float, w:Float, h:Float) {
		var c = s(5.0);
		var pts = [0.0, 0.0, w - c, 0.0, w, c, w, h, c, h, 0.0, h - c];
		g.lineStyle(Math.max(1.0, s(1.4)), COL_WHITE, 0.72);
		g.beginFill(0x12161A, 0.08);
		drawPolyPts(g, pts, 1.0, 1.0, x, y);
		g.endFill();
		g.lineStyle();
	}

	function drawCameraParams(g:Graphics) {
		setText(tfCamRes, camResStr, fCpB, s(15.0), COL_WHITE);
		setText(tfCamExp, camExpStr, fCpB, s(14.0), COL_WHITE);
		setText(tfCamEv, camEvStr, fCpB, s(15.0), COL_WHITE);
		setText(tfCamWb, camWbStr, fCpB, s(15.0), COL_WHITE);

		var bwBadge = s(24.0);
		var bhBadge = s(21.0);
		var gap = s(9.0);
		var row1W = bwBadge + gap + tfCamRes.textWidth;
		var row2W = bwBadge + gap + s(14.0) + s(4.0) + tfCamEv.textWidth + gap + tfCamWb.textWidth;
		var maxW = Math.max(row1W, row2W);

		var x0 = ax(1080.0 - 126.0) - maxW;
		var y0 = ay(214.0);

		// Row 1
		drawCamBadge(g, x0, y0, bwBadge, bhBadge);
		AntigravityIcons.draw(g, AntigravityIcons.CAM_VIDEO, x0 + (bwBadge - s(15.0)) * 0.5, y0 + (bhBadge - s(11.0)) * 0.5, s(15.0) / 40.0, COL_WHITE, 1.0, false);
		tfCamRes.x = x0 + bwBadge + gap;
		tfCamRes.y = y0 + (bhBadge - tfCamRes.textHeight) * 0.45;

		// Row 2
		var y1 = y0 + bhBadge + s(8.0);
		drawCamBadge(g, x0, y1, bwBadge, bhBadge);
		tfCamExp.x = x0 + (bwBadge - tfCamExp.textWidth) * 0.5 - s(1.0);
		tfCamExp.y = y1 + (bhBadge - tfCamExp.textHeight) * 0.45;

		var evX = x0 + bwBadge + gap;
		AntigravityIcons.draw(g, AntigravityIcons.CAM_EV, evX, y1 + (bhBadge - s(14.0)) * 0.5, s(14.0) / 39.69, COL_WHITE, 1.0, true);
		tfCamEv.x = evX + s(14.0 + 4.0);
		tfCamEv.y = y1 + (bhBadge - tfCamEv.textHeight) * 0.45;
		tfCamWb.x = tfCamEv.x + tfCamEv.textWidth + gap;
		tfCamWb.y = tfCamEv.y;

		// Row 3: camera mode's zoom
		if (zoomStr != "") {
			setText(tfZoom, zoomStr, fCpB, s(15.0), COL_WHITE);
			tfZoom.x = evX;
			tfZoom.y = y1 + bhBadge + s(8.0) + (bhBadge - tfZoom.textHeight) * 0.45;
		}
	}

	// ---- #3 Native Home Point (shown only when Player Marker is OFF) ----------------------------
	function drawHomePoint(g:Graphics) {
		var cy = ay(421.0);
		var hScale = s(34.0) / 40.0;
		var hH = 27.46 * hScale;
		if (homeStr == "L") {
			AntigravityIcons.draw(g, AntigravityIcons.HOME_POINT, ax(84.0), cy - hH * 0.5, hScale, COL_HOME, 1.0, true);
		} else if (homeStr == "R") {
			AntigravityIcons.drawMirrored(g, AntigravityIcons.HOME_POINT, ax(1080.0 - 84.0), cy - hH * 0.5, hScale, COL_HOME, 1.0, true);
		} else {
			var comma = homeStr.indexOf(",");
			if (comma >= 0) {
				var u = Std.parseFloat(homeStr.substr(0, comma));
				var v = Std.parseFloat(homeStr.substr(comma + 1));
				if (Math.isNaN(u)) u = 0.5;
				if (Math.isNaN(v)) v = 0.5;
				if (u < 0.06) u = 0.06;
				if (u > 0.94) u = 0.94;
				if (v < 0.08) v = 0.08;
				if (v > 0.88) v = 0.88;
				var cScale = s(20.0) / 24.0;
				AntigravityIcons.draw(g, AntigravityIcons.HOME_POINT_DOWN, bx + bw * u - s(10.0), by + bh * v - s(10.0), cScale, COL_HOME, 1.0, true);
			}
		}
	}

	// ---- #4 Navigation Point & FPV Artificial Horizon ------------------------------------------
	function drawNavAndHorizon(g:Graphics) {
		if (!crosshairOn) {
			horizonSp.visible = false;
			return;
		}
		var cx = ax(540.0);
		var cy = ay(540.0);
		var navCol = downwardCrit ? COL_SPORT : (downwardStr != "" && oaState == "warn" ? COL_YELLOW : COL_WHITE);

		// Antigravity A1 always displays the crisp <> open-hexagon reticle in both FreeMotion & FPV modes
		var nScale = s(52.0) / 40.0;
		var nW = 40.0 * nScale;
		var nH = 32.8 * nScale;
		AntigravityIcons.draw(g, AntigravityIcons.NAV_POINT, cx - nW * 0.5, cy - nH * 0.5, nScale, navCol, 1.0, true);

		if (isFpv) {
			// FPV (Acro): symmetric 2-segment rotating artificial horizon sitting cleanly outside <>
			horizonSp.visible = true;
			horizonSp.x = cx;
			var pitchOff = Math.max(-s(110.0), Math.min(s(110.0), s(pitchDeg * 1.4)));
			horizonSp.y = cy + pitchOff;
			horizonSp.rotation = -rollDeg;

			var hg = horizonGfx.graphics;
			var halfGap = s(38.0);
			var halfSpan = s(88.0);
			var dropH = s(8.0);

			// Dark under-stroke for readability on bright sky
			hg.lineStyle(Math.max(2.2, s(4.2)), 0x000000, 0.58);
			hg.moveTo(-halfSpan, dropH); hg.lineTo(-halfSpan, 0.0); hg.lineTo(-halfGap, 0.0);
			hg.moveTo(halfGap, 0.0); hg.lineTo(halfSpan, 0.0); hg.lineTo(halfSpan, dropH);

			// Crisp white L-shaped horizon wings
			hg.lineStyle(Math.max(1.5, s(2.5)), 0xFFFFFF, 0.94);
			hg.moveTo(-halfSpan, dropH); hg.lineTo(-halfSpan, 0.0); hg.lineTo(-halfGap, 0.0);
			hg.moveTo(halfGap, 0.0); hg.lineTo(halfSpan, 0.0); hg.lineTo(halfSpan, dropH);
			hg.lineStyle();
		} else {
			horizonSp.visible = false;
		}
	}

	// ---- Bottom Chamfered Cockpit Wings (904 x 163.2 at bottom 148 in 1080x1080) ----------------
	function drawCockpitWings(g:Graphics) {
		var tx = ax(88.0);
		var ty = ay(1080.0 - 148.0 - 163.2);
		var sx = s(904.0 / 853.0);
		var sy = s(163.2 / 154.0);

		// 1. Wide downward frosted aprons under outer chevrons
		var mSubL = radialMatrix(tx + 268.0 * sx, ty + 108.0 * sy, 235.0 * sx, 62.0 * sy);
		var mSubR = radialMatrix(tx + 585.0 * sx, ty + 108.0 * sy, 235.0 * sx, 62.0 * sy);
		var subCols:Array<UInt> = isFpv ? [0x2CE4F4, 0x1496B4, 0x0A6078] : [0xE4E4E4, 0xC8C8C8, 0x737373];
		var subAlps = isFpv ? [0.26, 0.11, 0.0] : [0.21, 0.10, 0.0];
		var subRats = isFpv ? [0, 148, 255] : [0, 143, 255];

		g.beginGradientFill(GradientType.RADIAL, subCols, subAlps, subRats, mSubL);
		drawPolyPts(g, [353.79,152.66, 380.0,176.0, 18.0,176.0, 54.77,152.66, 287.81,107.06], sx, sy, tx, ty);
		g.endFill();

		g.beginGradientFill(GradientType.RADIAL, subCols, subAlps, subRats, mSubR);
		drawPolyPts(g, [499.01,152.66, 473.0,176.0, 835.0,176.0, 798.03,152.66, 564.99,107.06], sx, sy, tx, ty);
		g.endFill();

		// 2. Main frosted wing fills (no vertical outer seam)
		var wCols:Array<UInt> = isFpv ? [0x2CE4F4, 0x1496B4, 0x0A6078] : [0xE8E8E8, 0xB8B8B8, 0x737373];
		var wAlps = isFpv ? [0.38, 0.16, 0.0] : [0.28, 0.14, 0.0];
		var wRats = isFpv ? [0, 166, 255] : [0, 148, 255];

		var mWL = linearMatrix(tx + 324.64 * sx, ty + 46.32 * sy, tx + 20.0 * sx, ty + 82.05 * sy);
		g.beginGradientFill(GradientType.LINEAR, wCols, wAlps, wRats, mWL);
		drawPolyPts(g, [330.78,46.14, 286.69,96.93, 43.78,140.42, 0.53,115.12, 8.82,41.39, 159.80,35.94, 169.84,30.10, 293.80,30.10], sx, sy, tx, ty);
		g.endFill();

		var mWR = linearMatrix(tx + 528.16 * sx, ty + 46.32 * sy, tx + 833.0 * sx, ty + 82.05 * sy);
		g.beginGradientFill(GradientType.LINEAR, wCols, wAlps, wRats, mWR);
		drawPolyPts(g, [522.02,46.14, 566.11,96.93, 809.02,140.42, 852.27,115.12, 843.98,41.39, 693.01,35.94, 682.96,30.10, 559.00,30.10], sx, sy, tx, ty);
		g.endFill();

		// 3. Faded inner polygon strokes + top/bottom/sub chamfered rails
		var inCols:Array<UInt> = isFpv
			? [0x30E0F0, 0x30E0F0, 0x30E0F0, 0x30E0F0, 0x30E0F0]
			: [0xFFFFFF, 0xFFFFFF, 0xFFFFFF, 0xFFFFFF, 0xFFFFFF, 0xFFFFFF];
		var inAlps = isFpv ? [0.0, 0.74, 0.86, 0.28, 0.0] : [0.0, 0.34, 0.52, 0.48, 0.14, 0.0];
		var inRats = isFpv ? [0, 46, 204, 237, 255] : [0, 46, 140, 204, 237, 255];

		var leftInnerPts = [8.82,41.39, 159.80,35.94, 169.84,30.10, 293.80,30.10, 330.78,46.14, 286.69,96.93, 43.78,140.42];
		drawFadedRibbon(g, leftInnerPts, sx, sy, tx, ty, s(0.50), inCols, inAlps, inRats, 18.0, 0.0, 331.0, 0.0);

		var rightInnerPts = [843.98,41.39, 693.01,35.94, 682.96,30.10, 559.00,30.10, 522.02,46.14, 566.11,96.93, 809.02,140.42];
		drawFadedRibbon(g, rightInnerPts, sx, sy, tx, ty, s(0.50), inCols, inAlps, inRats, 835.0, 0.0, 522.0, 0.0);

		var railCols:Array<UInt> = isFpv ? [0x30E0F0, 0x30E0F0, 0x30E0F0, 0x30E0F0] : [0xFFFFFF, 0xFFFFFF, 0xFFFFFF, 0xFFFFFF];
		var railAlps = isFpv ? [0.0, 0.84, 0.86, 0.42] : [0.0, 0.68, 0.76, 0.32];
		var railRats = [0, 36, 199, 255];

		var leftTopRail = [70.39,14.59, 94.72,33.76, 156.80,31.85, 168.14,26.29, 293.80,26.29, 368.14,58.77];
		var leftBotRail = [319.88,65.20, 287.81,101.10, 43.78,144.80, 16.81,129.42];
		drawFadedRibbon(g, leftTopRail, sx, sy, tx, ty, s(0.55), railCols, railAlps, railRats, 0.0, 0.0, 368.0, 0.0);
		drawFadedRibbon(g, leftBotRail, sx, sy, tx, ty, s(0.55), railCols, railAlps, railRats, 0.0, 0.0, 368.0, 0.0);

		var rightTopRail = [782.41,14.59, 758.08,33.76, 696.00,31.85, 684.66,26.29, 559.00,26.29, 484.66,58.77];
		var rightBotRail = [532.93,65.20, 564.99,101.10, 809.02,144.80, 835.99,129.42];
		drawFadedRibbon(g, rightTopRail, sx, sy, tx, ty, s(0.55), railCols, railAlps, railRats, 853.0, 0.0, 485.0, 0.0);
		drawFadedRibbon(g, rightBotRail, sx, sy, tx, ty, s(0.55), railCols, railAlps, railRats, 853.0, 0.0, 485.0, 0.0);

		// Sub-wing chevron top rail
		var subRailCols:Array<UInt> = isFpv ? [0x2CE4F4, 0x2CE4F4, 0x2CE4F4] : [0xFFFFFF, 0xFFFFFF, 0xFFFFFF];
		var subRailAlps = isFpv ? [0.06, 0.36, 0.10] : [0.04, 0.36, 0.08];
		drawFadedRibbon(g, [353.79,152.66, 287.81,107.06, 54.77,152.66], sx, sy, tx, ty, s(0.45), subRailCols, subRailAlps, [0, 184, 255], 55.0, 130.0, 354.0, 130.0);
		drawFadedRibbon(g, [499.01,152.66, 564.99,107.06, 798.03,152.66], sx, sy, tx, ty, s(0.45), subRailCols, subRailAlps, [0, 184, 255], 798.0, 130.0, 499.0, 130.0);

		// 4. FPV Mode lower wing cyan accent ribbon (double-pass soft glow without GlowFilter)
		if (isFpv) {
			var fpvCols:Array<UInt> = [0x2CE4F4, 0x2CE4F4, 0x2CE4F4];
			drawFadedRibbon(g, leftBotRail, sx, sy, tx, ty, s(2.5), fpvCols, [0.0, 0.24, 0.22], [0, 60, 255], 0.0, 0.0, 320.0, 0.0);
			drawFadedRibbon(g, leftBotRail, sx, sy, tx, ty, s(1.05), fpvCols, [0.0, 0.92, 0.85], [0, 50, 255], 0.0, 0.0, 320.0, 0.0);
			drawFadedRibbon(g, rightBotRail, sx, sy, tx, ty, s(2.5), fpvCols, [0.0, 0.24, 0.22], [0, 60, 255], 853.0, 0.0, 533.0, 0.0);
			drawFadedRibbon(g, rightBotRail, sx, sy, tx, ty, s(1.05), fpvCols, [0.0, 0.92, 0.85], [0, 50, 255], 853.0, 0.0, 533.0, 0.0);
		}
	}

	inline function wingPx(pctX:Float):Float return ax(88.0 + 904.0 * pctX);
	inline function wingPy(pctY:Float):Float return ay((1080.0 - 148.0 - 163.2) + 163.2 * pctY);

	// ---- Left Wing Telemetry (#5 Storage, #6 AC Battery, #7 Grip, #8 Goggles) -------------------
	function drawLeftWingContent() {
		// #5 Storage above Left Wing (-1.41 deg)
		spStorage.x = wingPx(0.2019);
		spStorage.y = wingPy(0.018);
		spStorage.rotation = -1.41;
		setText(tfStoAc, stoAcStr, fCpB, s(14.5), COL_WHITE);
		setText(tfStoGog, stoGogStr, fCpB, s(14.5), COL_WHITE);
		var icoW = s(18.0);
		var icoH = s(15.0);
		var gap = s(4.0);
		var sepGap = s(7.0);
		var totalStoW = icoW + gap + tfStoAc.textWidth + sepGap + s(1.5) + sepGap + icoW + gap + tfStoGog.textWidth;
		var sx0 = -totalStoW * 0.5;
		var gs = gfxStorage.graphics;
		AntigravityIcons.draw(gs, AntigravityIcons.STORAGE_DRONE, sx0, -icoH * 0.5, icoW / 40.0, COL_WHITE, 1.0, true);
		tfStoAc.x = sx0 + icoW + gap;
		tfStoAc.y = -tfStoAc.textHeight * 0.54;
		var sepX = tfStoAc.x + tfStoAc.textWidth + sepGap;
		gs.beginFill(COL_WHITE, 0.45);
		gs.drawRect(sepX, -s(6.0), s(1.5), s(12.0));
		gs.endFill();
		var gogIcoX = sepX + s(1.5) + sepGap;
		AntigravityIcons.draw(gs, AntigravityIcons.STORAGE_GOGGLES, gogIcoX, -icoH * 0.5, icoW / 40.0, COL_WHITE, 1.0, true);
		tfStoGog.x = gogIcoX + icoW + gap;
		tfStoGog.y = -tfStoGog.textHeight * 0.54;

		// #6 AC Battery + Remaining Flight Time (-6.17 deg)
		spAcBatt.x = wingPx(0.254);
		spAcBatt.y = wingPy(0.3517);
		spAcBatt.rotation = -6.17;
		var linkLost = (hdLevel <= 0);
		setText(tfFlightTime, linkLost ? "--" : flightTimeStr, fCpBi, s(19.0), linkLost ? COL_GRAY : COL_WHITE);
		var bwBat = s(40.0);
		var bhBat = s(23.91);
		var totalBatW = tfFlightTime.textWidth + s(7.0) + bwBat;
		var bx0 = -totalBatW * 0.5;
		tfFlightTime.x = bx0;
		tfFlightTime.y = -tfFlightTime.textHeight * 0.52;

		var bIconX = bx0 + tfFlightTime.textWidth + s(7.0);
		var bIconY = -bhBat * 0.5;
		var bScale = bwBat / 40.0;
		var ga = gfxAcBatt.graphics;
		if (!linkLost) {
			var pctF = Math.max(0.0, Math.min(100.0, battPct)) / 100.0;
			var fillCol = battState == 2 ? COL_RED : (battState == 1 ? COL_HOME : COL_WHITE);
			var fillAlp = battState == 2 ? 0.88 : (battState == 1 ? 0.78 : 0.34);
			var fw = 28.0 * pctF * bScale;
			if (fw > 0.5) {
				ga.beginFill(fillCol, fillAlp);
				ga.drawRoundRect(bIconX + 4.0 * bScale, bIconY + 4.0 * bScale, fw, 15.9 * bScale, s(1.6));
				ga.endFill();
			}
		}
		AntigravityIcons.draw(ga, AntigravityIcons.BATTERY_DRONE, bIconX, bIconY, bScale, linkLost ? COL_GRAY : COL_WHITE, 1.0, true);
		if (!linkLost && battPct > 0) {
			setText(tfBattPct, Std.string(battPct), fCpB, s(12.0), COL_WHITE);
			tfBattPct.x = bIconX + (bwBat - s(4.0) - tfBattPct.textWidth) * 0.5 - s(1.5);
			tfBattPct.y = -tfBattPct.textHeight * 0.54;
		}

		// #7 Grip Battery & #8 Vision Goggles Battery (-5.91 deg)
		spSubBatt.x = wingPx(0.2477);
		spSubBatt.y = wingPy(0.5471);
		spSubBatt.rotation = -5.91;
		setText(tfGripBatt, gripPctStr, fCpBi, s(17.5), COL_WHITE);
		setText(tfGogBatt, gogglesPctStr, fCpBi, s(17.5), COL_WHITE);
		var gripW = s(15.8);
		var gripH = s(19.0);
		var gogW = s(19.0);
		var gogH = s(16.0);
		var totalSubW = tfGripBatt.textWidth + s(4.0) + gripW + s(9.0) + tfGogBatt.textWidth + s(4.0) + gogW;
		var sxSub = -totalSubW * 0.5;
		var gsub = gfxSubBatt.graphics;

		tfGripBatt.x = sxSub;
		tfGripBatt.y = -tfGripBatt.textHeight * 0.54;
		var gripX = sxSub + tfGripBatt.textWidth + s(4.0);
		AntigravityIcons.draw(gsub, AntigravityIcons.GRIP_CONTROLLER, gripX, -gripH * 0.5, gripW / 33.29, COL_WHITE, 1.0, true);

		tfGogBatt.x = gripX + gripW + s(9.0);
		tfGogBatt.y = -tfGogBatt.textHeight * 0.54;
		var gogX = tfGogBatt.x + tfGogBatt.textWidth + s(4.0);
		AntigravityIcons.draw(gsub, AntigravityIcons.VISION_GOGGLES, gogX, -gogH * 0.5, gogW / 40.0, COL_WHITE, 1.0, true);
	}

	// ---- Right Wing Telemetry (#11 Mode, #12 D/H, #13 Signals) ----------------------------------
	function drawRightWingContent() {
		// #11 Mode Bracket (+7.4 deg)
		spMode.x = wingPx(0.6965);
		spMode.y = wingPy(0.4168);
		spMode.rotation = 7.4;
		var mbW = s(50.0);
		var mbH = s(36.4);
		AntigravityIcons.draw(gfxMode.graphics, AntigravityIcons.MODE_BRACKETS, -mbW * 0.5, -mbH * 0.5, mbW / 40.0, COL_WHITE, 0.84, true);
		var modeCol = flightMode == "S" ? COL_SPORT : COL_WHITE;
		setText(tfMode, flightMode, fCpBi, flightMode == "ATTI" ? s(12.0) : s(20.0), modeCol);
		tfMode.x = -tfMode.textWidth * 0.5 - s(1.5);
		tfMode.y = -tfMode.textHeight * 0.54;

		// #12 Line 1: D <dist> <hspeed> (+7.77 deg)
		spTelem1.x = wingPx(0.8057);
		spTelem1.y = wingPy(0.4168);
		spTelem1.rotation = 7.77;
		setText(tfDKey, "D", fCpBi, s(17.5), COL_WHITE);
		setText(tfDVal, hdLevel <= 0 ? "--m" : distStr, fCpBi, s(17.5), COL_WHITE);
		setText(tfHs, hdLevel <= 0 ? "--m/s" : hsStr, fCpBi, s(13.0), COL_WHITE, 0.96);
		var w1 = tfDKey.textWidth + s(5.0) + tfDVal.textWidth + s(5.0) + tfHs.textWidth;
		var tx1 = -w1 * 0.5;
		tfDKey.x = tx1; tfDKey.y = -tfDKey.textHeight * 0.56;
		tfDVal.x = tx1 + tfDKey.textWidth + s(5.0); tfDVal.y = tfDKey.y;
		tfHs.x = tfDVal.x + tfDVal.textWidth + s(5.0);
		tfHs.y = tfDVal.y + tfDVal.textHeight - tfHs.textHeight - s(1.5);

		// #12 Line 2: H <alt> <vspeed> (+6.84 deg)
		spTelem2.x = wingPx(0.7973);
		spTelem2.y = wingPy(0.5629);
		spTelem2.rotation = 6.84;
		setText(tfHKey, "H", fCpBi, s(17.5), COL_WHITE);
		setText(tfHVal, hdLevel <= 0 ? "--m" : altStr, fCpBi, s(17.5), COL_WHITE);
		setText(tfVs, hdLevel <= 0 ? "--m/s" : vsStr, fCpBi, s(13.0), COL_WHITE, 0.96);
		var w2 = tfHKey.textWidth + s(5.0) + tfHVal.textWidth + s(5.0) + tfVs.textWidth;
		var tx2 = -w2 * 0.5;
		tfHKey.x = tx2; tfHKey.y = -tfHKey.textHeight * 0.56;
		tfHVal.x = tx2 + tfHKey.textWidth + s(5.0); tfHVal.y = tfHKey.y;
		tfVs.x = tfHVal.x + tfHVal.textWidth + s(5.0);
		tfVs.y = tfHVal.y + tfHVal.textHeight - tfVs.textHeight - s(1.5);

		// #13 Above Right Wing Signals (+2.0 deg)
		spSignals.x = wingPx(0.779);
		spSignals.y = wingPy(0.032);
		spSignals.rotation = 2.0;

		var badgeW = s(22.0);
		var badgeH = s(15.0);
		var barsW = s(3.0 * 4 + 2.5 * 3); // 19.5
		var sigGroupW = badgeW + s(5.0) + barsW;
		var gnssW = s(19.0) + s(5.0) + s(24.0); // fixed-width sat count
		var oaW = s(21.0);
		var grpGap = s(10.0);
		var totalSigW = sigGroupW + grpGap + sigGroupW + grpGap + gnssW + grpGap + oaW;
		var cx0 = -totalSigW * 0.5;
		var gs = gfxSignals.graphics;

		drawSigGroup(gs, AntigravityIcons.RC_BADGE, cx0, badgeW, badgeH, rcLevel);
		cx0 += sigGroupW + grpGap;
		drawSigGroup(gs, AntigravityIcons.HD_BADGE, cx0, badgeW, badgeH, hdLevel);
		cx0 += sigGroupW + grpGap;

		// GNSS Satellite + fixed-width count
		var linkLost = (hdLevel <= 0);
		var gnssCol = linkLost ? COL_GRAY : (gnssCount < 6 ? COL_OA_RED : (gnssCount <= 10 ? COL_AMBER : COL_WHITE));
		AntigravityIcons.draw(gs, AntigravityIcons.GNSS_SAT, cx0, -s(9.5), s(19.0) / 40.0, gnssCol, 1.0, true);
		setText(tfGnss, linkLost ? "--" : Std.string(gnssCount), fCpB, s(18.5), gnssCol);
		tfGnss.x = cx0 + s(19.0 + 4.0);
		tfGnss.y = -tfGnss.textHeight * 0.54;
		cx0 += gnssW + grpGap;

		// Obstacle Avoidance icon
		var oaCol = linkLost ? COL_GRAY : (oaState == "off" ? COL_OA_RED : (oaState == "warn" ? COL_AMBER : COL_WHITE));
		var oaIcon = (!linkLost && oaState == "off") ? AntigravityIcons.OA_OFF : AntigravityIcons.OA_ON;
		var oaScale = oaState == "off" ? (s(21.0) / 40.0) : (s(21.0) / 37.93);
		AntigravityIcons.draw(gs, oaIcon, cx0, -s(10.5), oaScale, oaCol, 1.0, true);
	}

	function drawSigGroup(g:Graphics, badge:Array<Array<Array<Float>>>, x:Float, badgeW:Float, badgeH:Float, level:Int) {
		var col = level <= 0 ? COL_GRAY : (level == 1 ? COL_OA_RED : (level == 2 ? COL_AMBER : COL_WHITE));
		AntigravityIcons.draw(g, badge, x, -badgeH * 0.5, badgeW / 40.0, col, 1.0, true);
		var bx0 = x + badgeW + s(5.0);
		var barHeights = [5.0, 8.0, 11.0, 14.0];
		var barW = s(3.0);
		var barGap = s(2.5);
		var botY = badgeH * 0.5;
		for (i in 0...4) {
			var bh = s(barHeights[i]);
			var active = i < level;
			g.beginFill(active ? col : COL_WHITE, active ? 1.0 : 0.28);
			g.drawRoundRect(bx0 + i * (barW + barGap), botY - bh, barW, bh, s(1.0));
			g.endFill();
		}
	}

	// ---- #9 Center Circular Radar & #10 Downward Vision Sensing ---------------------------------
	function drawRadarAndDownward(g:Graphics) {
		var cx = wingPx(0.50);
		var cy = wingPy(0.52);
		var radR = s(67.0); // 134 x 134 logical circular radar

		// #10 Downward Vision Sensing (< 10 m)
		if (downwardStr != "") {
			var dyBase = cy - radR - s(18.0);
			var barW = s(112.0);
			var barH = s(9.0);
			var barX = cx - barW * 0.5;
			var barCol = downwardCrit ? COL_SPORT : COL_AMBER;

			var mBar = linearMatrix(barX, dyBase, barX + barW, dyBase);
			g.beginGradientFill(GradientType.LINEAR, [barCol, barCol, barCol, barCol], [0.0, 0.96, 0.96, 0.0], [0, 71, 184, 255], mBar);
			drawPolyPts(g, [0.0,0.0, 116.0,0.0, 116.0,3.2, 65.5,3.2, 60.2,8.8, 55.8,8.8, 50.5,3.2, 0.0,3.2], barW / 116.0, barH / 8.8, barX, dyBase);
			g.endFill();

			setText(tfDownward, downwardStr, fCpB, s(14.0), barCol, 1.0, TextFormatAlign.CENTER, s(80.0));
			tfDownward.x = cx - s(40.0);
			tfDownward.y = dyBase - s(3.0) - tfDownward.textHeight;
		}

		// #9 Circular Radar backdrop fading to 0 at perimeter (no hard dark ring)
		var discR = s(123.0 * (134.0 / 248.0)); // ~66.5
		var mDisc = radialMatrix(cx, cy, discR, discR);
		g.beginGradientFill(GradientType.RADIAL, [0x141619, 0x22252A, 0x32363D, 0x32363D], [0.78, 0.54, 0.16, 0.0], [0, 133, 209, 255], mDisc);
		g.drawCircle(cx, cy, discR);
		g.endFill();

		// 3 concentric rings matching 248px SVG viewBox
		var rScale = s(134.0 / 248.0);
		var rings:Array<Array<Dynamic>> = [
			[94.61 * rScale, 0x1A1D22, 0.28, 0x9E9E9E, 0.72, 1.084 * rScale],
			[68.65 * rScale, 0x181B1F, 0.24, 0x747474, 0.78, 1.8 * rScale],
			[42.68 * rScale, 0x14171B, 0.20, 0x747474, 0.78, 1.8 * rScale]
		];
		for (rg in rings) {
			g.lineStyle(Math.max(0.8, rg[5]), rg[3], rg[4]);
			g.beginFill(rg[1], rg[2]);
			g.drawCircle(cx, cy, rg[0]);
			g.endFill();
			g.lineStyle();
		}

		// Dashed blue-grey inner ring (r = 93.52 * rScale)
		var dashR = 93.52 * rScale;
		var numDash = 48;
		g.lineStyle(Math.max(0.8, 1.2 * rScale), 0x7094A1, 0.85);
		for (d in 0...numDash) {
			var a0 = (d / numDash) * Math.PI * 2.0;
			var a1 = ((d + 0.5) / numDash) * Math.PI * 2.0;
			g.moveTo(cx + Math.cos(a0) * dashR, cy + Math.sin(a0) * dashR);
			g.lineTo(cx + Math.cos(a1) * dashR, cy + Math.sin(a1) * dashR);
		}
		g.lineStyle();

		// Cyan 52-degree FOV cone pointing upward (-PI/2)
		var fovR = s(50.0);
		var halfFov = 26.0 * Math.PI / 180.0;
		var mFov = radialMatrix(cx, cy, fovR, fovR);
		g.beginGradientFill(GradientType.RADIAL, [0x49A5B3, 0x49A5B3], [0.70, 0.0], [30, 255], mFov);
		g.moveTo(cx, cy);
		for (k in 0...9) {
			var ang = -Math.PI * 0.5 - halfFov + (k / 8.0) * (halfFov * 2.0);
			g.lineTo(cx + Math.cos(ang) * fovR, cy + Math.sin(ang) * fovR);
		}
		g.lineTo(cx, cy);
		g.endFill();

		// North ('N') rotated around radar ring by -hdgDeg
		var northAng = (-hdgDeg) * Math.PI / 180.0 - Math.PI * 0.5;
		var nDist = s(52.0);
		setText(tfRadarN, "N", fCpB, s(11.0), COL_WHITE, 1.0, TextFormatAlign.CENTER, s(18.0));
		tfRadarN.x = cx + Math.cos(northAng) * nDist - s(9.0);
		tfRadarN.y = cy + Math.sin(northAng) * nDist - tfRadarN.textHeight * 0.52;

		// Center Antigravity aircraft chevron
		var drW = s(24.0);
		var drScale = drW / 40.0;
		var drH = 32.12 * drScale;
		AntigravityIcons.draw(g, AntigravityIcons.RADAR_DRONE, cx - drW * 0.5, cy - drH * 0.52, drScale, COL_WHITE, 1.0, true);

		// Dynamic yellow 'H' hexagon home badge (when GNSS >= 6 and homeDist >= 2m)
		if (gnssCount >= 6 && homeDist >= 2.0) {
			var hAng = homeDeg * Math.PI / 180.0 - Math.PI * 0.5;
			var hDistPx = Math.min(s(53.0), (homeDist / 160.0) * s(53.0));
			if (hDistPx < s(18.0)) hDistPx = s(18.0);
			var hx = cx + Math.cos(hAng) * hDistPx;
			var hy = cy + Math.sin(hAng) * hDistPx;
			var hexR = s(11.5);
			var hexH = s(10.5);
			g.beginFill(0x000000, 0.45);
			drawPolyPts(g, [-hexR*0.5, -hexH, hexR*0.5, -hexH, hexR, 0.0, hexR*0.5, hexH, -hexR*0.5, hexH, -hexR, 0.0], 1.0, 1.0, hx + s(1.0), hy + s(1.2));
			g.endFill();
			g.beginFill(COL_YELLOW, 1.0);
			drawPolyPts(g, [-hexR*0.5, -hexH, hexR*0.5, -hexH, hexR, 0.0, hexR*0.5, hexH, -hexR*0.5, hexH, -hexR, 0.0], 1.0, 1.0, hx, hy);
			g.endFill();
			setText(tfRadarH, "H", fCpB, s(13.0), 0x141414, 1.0, TextFormatAlign.CENTER, s(20.0));
			tfRadarH.x = hx - s(10.0);
			tfRadarH.y = hy - tfRadarH.textHeight * 0.54;
		}
	}

	// ---- #14 Notification Area (Above Right Wing, NO Grip RTH Diagram) --------------------------
	function drawNotifications(g:Graphics) {
		var rightEdge = ax(88.0 + 904.0 - 20.0);
		var curBottom = ay((1080.0 - 148.0 - 163.2) - 18.0);
		var gap = s(7.0);
		var cardW = s(316.0);
		var rad = s(5.0);

		// 1. Critical Coral-Red Card
		if (critText != "") {
			curBottom = drawNotifCard(g, tfNotifCrit, critText, rightEdge, curBottom, cardW, rad, COL_CRIT, 0.94, 0, 0.0, COL_WHITE, true, COL_WHITE) - gap;
		}

		// 2. Amber Caution Card (Frosted dark #1e2126 + amber ! triangle + amber #eeb128 text)
		if (cautionText != "") {
			curBottom = drawNotifCard(g, tfNotifCaution, cautionText, rightEdge, curBottom, cardW, rad, 0x1E2126, 0.88, COL_WHITE, 0.10, COL_AMBER, true, COL_AMBER) - gap;
		}

		// 3. Info Card (Frosted dark #24282e + subtle white border, NO Grip diagram)
		if (infoText != "") {
			curBottom = drawNotifCard(g, tfNotifInfo, infoText, rightEdge, curBottom, cardW, rad, 0x24282E, 0.82, COL_WHITE, 0.22, COL_WHITE, false, 0) - gap;
		}

		// 4. Compact Transient Toast Pill (ARMED / DISARMED / 25°)
		if (toastText != "") {
			var isOk = (toastKind == "ok");
			var isDis = (toastKind == "disarmed");
			var txtCol = isOk ? 0xD1FAE5 : (isDis ? 0xFEF08A : COL_WHITE);
			var bgCol = isOk ? 0x10281A : (isDis ? 0x2E2206 : 0x1E2126);
			var barCol = isOk ? 0x32D74B : (isDis ? COL_AMBER : COL_WHITE);
			var padX = s(14.0);
			var padY = s(7.0);
			var barW = s(4.0);
			var innerGap = s(9.0);

			tfToast.wordWrap = false;
			setText(tfToast, toastText, fBody, s(14.0), txtCol, 0.98);
			var pw = Math.max(s(54.0), padX * 2 + barW + innerGap + tfToast.textWidth + s(4.0));
			var ph = padY * 2 + Math.max(s(18.0), tfToast.textHeight);
			var px = rightEdge - pw;
			var py = curBottom - ph;

			g.lineStyle(Math.max(1.0, s(1.0)), barCol, 0.55);
			g.beginFill(bgCol, 0.90);
			g.drawRoundRect(px, py, pw, ph, rad);
			g.endFill();
			g.lineStyle();

			var barH = Math.min(s(16.0), ph - s(10.0));
			g.beginFill(barCol, 1.0);
			g.drawRoundRect(px + padX, py + (ph - barH) * 0.5, barW, barH, s(2.0));
			g.endFill();

			tfToast.x = px + padX + barW + innerGap;
			tfToast.y = py + (ph - tfToast.textHeight) * 0.48;
		}
	}

	function drawNotifCard(
		g:Graphics, tf:TextField, txt:String, rightEdge:Float, curBottom:Float, cardW:Float, rad:Float,
		bgCol:Int, bgAlp:Float, borderCol:Int, borderAlp:Float, txtCol:Int, showTri:Bool, triCol:Int
	):Float {
		var padX = s(12.0);
		var padY = s(8.0);
		var triW = showTri ? s(17.0) : 0.0;
		var triH = showTri ? s(15.0) : 0.0;
		var gap = showTri ? s(9.0) : 0.0;

		tf.wordWrap = true;
		tf.width = cardW - padX * 2 - triW - gap;
		setText(tf, txt, fBody, s(13.0), txtCol, 0.98);
		var contentH = Math.max(s(20.0), tf.textHeight + s(2.0));
		var cardH = Math.max(s(36.0), padY * 2 + contentH);
		var cardX = rightEdge - cardW;
		var cardY = curBottom - cardH;

		g.beginFill(0x000000, 0.35);
		g.drawRoundRect(cardX + s(1.0), cardY + s(3.0), cardW, cardH, rad);
		g.endFill();

		if (borderAlp > 0) g.lineStyle(Math.max(1.0, s(1.0)), borderCol, borderAlp);
		g.beginFill(bgCol, bgAlp);
		g.drawRoundRect(cardX, cardY, cardW, cardH, rad);
		g.endFill();
		g.lineStyle();

		if (showTri) {
			AntigravityIcons.draw(g, AntigravityIcons.WARN_TRI, cardX + padX, cardY + (cardH - triH) * 0.5, triW / 20.0, triCol, 1.0, false);
		}
		tf.x = cardX + padX + triW + gap;
		tf.y = cardY + (cardH - tf.textHeight) * 0.46;
		return cardY;
	}
}
