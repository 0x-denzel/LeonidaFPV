// 1:1 DJI Goggles 3 / O4 Air Unit OSD renderer ported from derafpv/Content/StreamOverlays/dji-goggles3-osd.
// Built as a self-contained Sprite inside Osd.hx's stage hierarchy.

import flash.display.Graphics;
import flash.display.Shape;
import flash.display.Sprite;
import flash.filters.GlowFilter;
import flash.text.Font;
import flash.text.TextField;
import flash.text.TextFieldAutoSize;
import flash.text.TextFormat;
import flash.text.TextFormatAlign;

@:font("Saira-BoldItalic.ttf", " -~°×·—")
class SairaBoldItalicFont extends Font {}

@:font("Saira-ExtraBoldItalic.ttf", " -~°×·—")
class SairaExtraBoldItalicFont extends Font {}

@:font("Saira-ExtraBold.ttf", " -~°×·—")
class SairaExtraBoldFont extends Font {}

@:font("OpenSans-Regular.ttf", " -~°×")
class OpenSansFont extends Font {}

class DjiOsd extends Sprite {
	static inline var COL_WHITE = 0xFFFFFF;
	static inline var COL_ORANGE = 0xE88318;
	static inline var COL_RED = 0xE31B23;
	static inline var COL_GNSS_RED = 0xF31628;
	static inline var COL_GNSS_DARK_RED = 0x590C18;
	static inline var COL_GRAY = 0x9CA3AF;
	static inline var COL_BATT_FILL = 0xA1A1A1;
	static inline var COL_CARD_DARK = 0x1D2022;
	static inline var COL_REC_RED = 0xF31628;

	var fBi:String;
	var fEbi:String;
	var fEb:String;
	var fOs:String;

	var textShadow:Array<flash.filters.BitmapFilter>;

	var bx:Float = 0;
	var by:Float = 0;
	var bw:Float = 0;
	var bh:Float = 0;
	var sc:Float = 1.0;

	var lastPayload:String = "";
	var lastAlerts:String = "";
	var dirty:Bool = true;

	// State fields parsed from payload
	var isO4:Bool = false;
	var modeStr:String = "N";
	var altStr:String = "55m";
	var vsStr:String = "2m/s";
	var distStr:String = "40m";
	var hsStr:String = "2m/s";
	var groundStr:String = "";
	var battStr:String = "80";
	var battState:Int = 0;
	var battPct:Int = 80;
	var flightTimeStr:String = "15'30\"";
	var rcLevel:Int = 4;
	var hdLevel:Int = 4;
	var bitrateStr:String = "24";
	var visionState:String = "ok";
	var gnssCount:Int = 20;
	var gogglesBattStr:String = "75%";
	var gimbalOn:Bool = true;
	var gimbalDeg:Float = 10;
	var recTimeStr:String = "";
	var storageAcStr:String = "15min";
	var storageGogStr:String = "10min";
	var homeStr:String = "L";
	var zoomStr:String = "";

	var infoText:String = "";
	var statusSev:String = "";
	var statusText:String = "";

	// Drawing surface & pooled TextFields
	var gfx:Shape;

	var tfHomeH:TextField;
	var tfStoAc:TextField;
	var tfStoGog:TextField;
	var tfRecTime:TextField;
	var tfModeC:TextField;
	var tfGimbalDeg:TextField;
	var tfZoom:TextField;

	var tfPromptInfo:TextField;
	var tfPromptStatus:TextField;

	var tfVs:TextField;
	var tfHLabel:TextField;
	var tfHVal:TextField;
	var tfHs:TextField;
	var tfDLabel:TextField;
	var tfDVal:TextField;
	var tfGround:TextField;

	var tfO4Volts:TextField;
	var tfBattPct:TextField;
	var tfFlightTime:TextField;
	var tfRcTag:TextField;
	var tfHdTag:TextField;
	var tfBitrateNum:TextField;
	var tfBitrateUnit:TextField;
	var tfGnss:TextField;
	var tfGogBatt:TextField;

	public function fontNames():Array<String> {
		return [fEb, fOs, fEbi];
	}

	public function new() {
		super();
		Font.registerFont(SairaBoldItalicFont);
		Font.registerFont(SairaExtraBoldItalicFont);
		Font.registerFont(SairaExtraBoldFont);
		Font.registerFont(OpenSansFont);
		fBi = new SairaBoldItalicFont().fontName;
		fEbi = new SairaExtraBoldItalicFont().fontName;
		fEb = new SairaExtraBoldFont().fontName;
		fOs = new OpenSansFont().fontName;

		textShadow = [new GlowFilter(0x000000, 0.88, 2.8, 2.8, 3.2, 1)];

		// Do not attach GlowFilter to vector Shapes: Scaleform renders filtered Shapes black.
		// Icons and ticks draw their own subtle vector drop shadow instead.
		gfx = new Shape();
		addChild(gfx);

		tfHomeH = makeTf(textShadow);
		tfStoAc = makeTf(textShadow);
		tfStoGog = makeTf(textShadow);
		tfRecTime = makeTf(textShadow);
		tfModeC = makeTf(textShadow);
		tfGimbalDeg = makeTf(textShadow);
		tfZoom = makeTf(textShadow);

		tfPromptInfo = makeTf(null);
		tfPromptInfo.multiline = true;
		tfPromptInfo.wordWrap = true;
		tfPromptStatus = makeTf(null);
		tfPromptStatus.multiline = true;
		tfPromptStatus.wordWrap = true;

		tfVs = makeTf(textShadow);
		tfHLabel = makeTf(textShadow);
		tfHVal = makeTf(textShadow);
		tfHs = makeTf(textShadow);
		tfDLabel = makeTf(textShadow);
		tfDVal = makeTf(textShadow);
		tfGround = makeTf(textShadow);

		tfO4Volts = makeTf(textShadow);
		tfBattPct = makeTf(textShadow);
		tfFlightTime = makeTf(textShadow);
		tfRcTag = makeTf(textShadow);
		tfHdTag = makeTf(textShadow);
		tfBitrateNum = makeTf(textShadow);
		tfBitrateUnit = makeTf(textShadow);
		tfGnss = makeTf(textShadow);
		tfGogBatt = makeTf(textShadow);
	}

	function makeTf(flt:Array<flash.filters.BitmapFilter>):TextField {
		var t = new TextField();
		t.embedFonts = true;
		t.selectable = false;
		t.wordWrap = false;
		t.multiline = false;
		t.autoSize = TextFieldAutoSize.LEFT;
		if (flt != null) t.filters = flt;
		addChild(t);
		return t;
	}

	function setText(t:TextField, txt:String, font:String, px:Float, color:Int, alpha:Float = 1.0) {
		var sz = Math.max(8, Math.round(px));
		t.visible = true;
		t.alpha = alpha;
		var fmt = new TextFormat(font, sz, color);
		if (t.multiline) fmt.leading = -Math.round(sz * 0.34);
		t.defaultTextFormat = fmt;
		t.text = txt;
		t.setTextFormat(fmt);
	}

	public function setBox(x:Float, y:Float, w:Float, h:Float) {
		if (x == bx && y == by && w == bw && h == bh) return;
		bx = x;
		by = y;
		bw = w;
		bh = h;
		sc = Math.min(bh / 1080.0, bw / 1920.0);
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

	public function forceRedraw() {
		dirty = false;
		redraw();
	}

	function parsePayload(payload:String, alerts:String) {
		var p = payload.split("\t");
		if (p.length >= 22) {
			isO4 = (p[0] == "o4");
			modeStr = p[1];
			altStr = p[2];
			vsStr = p[3];
			distStr = p[4];
			hsStr = p[5];
			groundStr = p[6];
			battStr = p[7];
			battState = Std.parseInt(p[8]);
			battPct = Std.parseInt(p[9]);
			flightTimeStr = p[10];
			rcLevel = Std.parseInt(p[11]);
			hdLevel = Std.parseInt(p[12]);
			bitrateStr = p[13];
			visionState = p[14];
			gnssCount = Std.parseInt(p[15]);
			gogglesBattStr = p[16];
			gimbalOn = (p[17] != "");
			var gd = Std.parseFloat(p[17]);
			gimbalDeg = Math.isNaN(gd) ? 0 : gd;
			recTimeStr = p[18];
			storageAcStr = p[19];
			storageGogStr = p[20];
			homeStr = p[21];
			zoomStr = p.length > 22 ? p[22] : "";
		}
		var a = alerts.split("\t");
		infoText = a.length > 0 ? a[0] : "";
		statusSev = a.length > 1 ? a[1] : "";
		statusText = a.length > 2 ? a[2] : "";
	}

	function hideAllText() {
		for (t in [
			tfHomeH, tfStoAc, tfStoGog, tfRecTime, tfModeC, tfGimbalDeg, tfZoom,
			tfPromptInfo, tfPromptStatus,
			tfVs, tfHLabel, tfHVal, tfHs, tfDLabel, tfDVal, tfGround,
			tfO4Volts, tfBattPct, tfFlightTime, tfRcTag, tfHdTag,
			tfBitrateNum, tfBitrateUnit, tfGnss, tfGogBatt
		]) {
			t.visible = false;
		}
	}

	inline function s(px:Float):Float return px * sc;

	function redraw() {
		var g = gfx.graphics;
		g.clear();
		hideAllText();
		if (bw <= 10 || bh <= 10) return;

		var leftBase = bx;
		var rightEdge = bx + bw;
		var topBase = by;
		var botEdge = by + bh;

		// ---- #16 Home Point (avata2 when homeStr != "") ----
		if (!isO4 && homeStr != "") {
			drawHomePoint(g, leftBase, rightEdge, topBase);
		}

		// ---- #2 Storage Info (top-right, avata2) ----
		if (!isO4 && (storageAcStr != "" || storageGogStr != "")) {
			drawStorage(g, rightEdge, topBase);
		}

		// ---- #17 Recording Indicator (top-right above gimbal ladder) ----
		if (recTimeStr != "") {
			var recRight = rightEdge - s(88);
			var recTop = topBase + s(134);
			setText(tfRecTime, recTimeStr, fEbi, s(27), COL_WHITE);
			var tw = tfRecTime.textWidth;
			tfRecTime.x = recRight - tw - s(4);
			tfRecTime.y = recTop;
			var dotCx = tfRecTime.x - s(24) - s(7);
			var dotCy = recTop + tfRecTime.textHeight * 0.56;
			g.beginFill(COL_REC_RED, 1.0);
			g.drawCircle(dotCx, dotCy, s(7));
			g.endFill();
		}

		// ---- #3 Gimbal Slider (right-anchored, shown in all DJI modes when enabled) ----
		if (gimbalOn) {
			drawGimbal(g, rightEdge, topBase);
		}
		// Zoom, under the tilt scale (there without it too)
		if (zoomStr != "") {
			setText(tfZoom, zoomStr, fBi, s(29), COL_WHITE);
			tfZoom.x = rightEdge - s(93) - tfZoom.textWidth * 0.5 - s(2);
			tfZoom.y = topBase + s(850);
		}

		// ---- #5 Prompts (lower-right: right 128, bottom 132, width 564) ----
		if (infoText != "" || (statusSev != "" && statusText != "")) {
			drawPrompts(g, rightEdge, botEdge);
		}

		// ---- Bottom-Left Cluster (#15 Mode, #14 Telemetry, #13 Ground Dist) ----
		if (!isO4) {
			drawBottomLeft(g, leftBase, botEdge);
		}

		// ---- Bottom-Right Cluster (#12/#11 or #O4, #10 Signal, #9 Bitrate, #8 Vision, #7 GNSS, #6 Goggles) ----
		drawBottomRight(g, rightEdge, botEdge);
	}

	function drawHomePoint(g:Graphics, leftBase:Float, rightEdge:Float, topBase:Float) {
		var cy = topBase + bh * 0.5;
		var hScale = s(40.0) / 40.0;
		var hH = 27.46 * hScale;

		if (homeStr == "L") {
			AntigravityIcons.draw(g, AntigravityIcons.HOME_POINT, leftBase + s(64), cy - hH * 0.5, hScale, 0xFFAE2B, 1.0, true);
		} else if (homeStr == "R") {
			AntigravityIcons.drawMirrored(g, AntigravityIcons.HOME_POINT, rightEdge - s(64), cy - hH * 0.5, hScale, 0xFFAE2B, 1.0, true);
		} else {
			var cScale = s(28.0) / 24.0;
			var half = s(14.0);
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
				AntigravityIcons.draw(g, AntigravityIcons.HOME_CIRCLE_H, leftBase + bw * u - half, topBase + bh * v - half, cScale, 0xFFAE2B, 1.0, true);
			} else {
				var frac = Std.parseFloat(homeStr);
				if (Math.isNaN(frac)) frac = 0.5;
				if (frac < 0.06) frac = 0.06;
				if (frac > 0.94) frac = 0.94;
				AntigravityIcons.draw(g, AntigravityIcons.HOME_CIRCLE_H, leftBase + bw * frac - half, cy - half, cScale, 0xFFAE2B, 1.0, true);
			}
		}
	}

	function drawStorage(g:Graphics, rightEdge:Float, topBase:Float) {
		var rX = rightEdge - s(88);
		var y = topBase + s(56);
		var iconW = s(40);
		var iconH = s(26);
		var rowGap = s(10);

		if (storageAcStr != "") {
			var iconX = rX - iconW;
			DjiIcons.draw(g, DjiIcons.SA_CAM, iconX, y, iconW / 415.0, COL_WHITE, 1.0);
			DjiIcons.draw(g, DjiIcons.SA_TRI, iconX, y, iconW / 415.0, COL_WHITE, 1.0);
			setText(tfStoAc, storageAcStr, fBi, s(27), COL_WHITE);
			tfStoAc.x = iconX - s(10) - tfStoAc.textWidth - s(4);
			tfStoAc.y = y + (iconH - tfStoAc.textHeight) * 0.45;
			y += iconH + rowGap;
		}
		if (storageGogStr != "") {
			var iconX = rX - iconW;
			DjiIcons.draw(g, DjiIcons.SG_CAM, iconX, y, iconW / 416.0, COL_WHITE, 1.0);
			DjiIcons.draw(g, DjiIcons.SG_GOG, iconX, y, iconW / 416.0, COL_WHITE, 1.0);
			setText(tfStoGog, storageGogStr, fBi, s(27), COL_WHITE);
			tfStoGog.x = iconX - s(10) - tfStoGog.textWidth - s(4);
			tfStoGog.y = y + (iconH - tfStoGog.textHeight) * 0.45;
		}
	}

	function drawGimbal(g:Graphics, rightEdge:Float, topBase:Float) {
		var sliderLeft = rightEdge - s(106); // right-edge rail under REC / storage
		var sliderW = s(26);
		var sliderTop = topBase + s(228);
		var sliderH = s(610);
		var cx = sliderLeft + sliderW * 0.5;
		var totalTicks = 53;

		for (i in 0...totalTicks) {
			var ty = sliderTop + (i / (totalTicks - 1)) * sliderH;
			var tw = s(10);
			var th = s(1.8);
			var alp = 0.85;
			if (i % 10 == 2) {
				tw = s(24);
				th = s(2.2);
				alp = 1.0;
			} else if (i % 5 == 2) {
				tw = s(17);
			}
			g.beginFill(0x000000, alp * 0.45);
			g.drawRoundRect(cx - tw * 0.5 + s(1.2), ty - th * 0.5 + s(1.4), tw, th, s(1));
			g.endFill();
			g.beginFill(COL_WHITE, alp);
			g.drawRoundRect(cx - tw * 0.5, ty - th * 0.5, tw, th, s(1));
			g.endFill();
		}

		var pct = (75.0 - gimbalDeg) / 160.0;
		if (pct < 0.04) pct = 0.04;
		if (pct > 0.96) pct = 0.96;
		var my = sliderTop + pct * sliderH;
		var dotR = s(9);
		var dotCx = sliderLeft + sliderW - s(4) - dotR;
		g.beginFill(0x000000, 0.45);
		g.drawCircle(dotCx + s(1.2), my + s(1.4), dotR);
		g.endFill();
		g.beginFill(COL_WHITE, 1.0);
		g.drawCircle(dotCx, my, dotR);
		g.endFill();

		var degStr = Std.string(Math.round(gimbalDeg)) + "°";
		setText(tfGimbalDeg, degStr, fBi, s(29), COL_WHITE);
		tfGimbalDeg.x = (dotCx - dotR) - s(14) - tfGimbalDeg.textWidth - s(4);
		tfGimbalDeg.y = my - tfGimbalDeg.textHeight * 0.54;
	}

	function drawPrompts(g:Graphics, rightEdge:Float, botEdge:Float) {
		var cardW = s(640);
		var cardX = rightEdge - s(128) - cardW;
		var curBottom = botEdge - s(132);
		var gap = s(10);
		var rad = s(8);

		if (statusSev != "" && statusText != "") {
			var isCrit = (statusSev == "crit");
			var isOk = (statusSev == "ok");
			var isDisarmed = (statusSev == "disarmed");
			var isNeutral = (statusSev == "neutral");
			var isInfo = (statusSev == "info");
			var col = isOk ? 0xD1FAE5 : (isDisarmed ? 0xFEF08A : COL_WHITE);
			var bgCol = isCrit ? COL_RED : (isOk ? 0x10281A : (isDisarmed ? 0x2E2206 : COL_CARD_DARK));
			var bgAlp = isCrit ? 0.94 : (isNeutral ? 0.82 : 0.90);
			var borderCol = isCrit ? 0xFF8A8E : (isOk ? 0x34D399 : (isDisarmed ? 0xFBBF24 : (isNeutral ? 0xFFFFFF : (isInfo ? 0x22D3EE : COL_ORANGE))));
			var barCol = isCrit ? COL_WHITE : (isOk ? 0x34D399 : (isDisarmed ? 0xFBBF24 : (isNeutral ? COL_WHITE : (isInfo ? 0x22D3EE : COL_ORANGE))));

			var padX = isNeutral ? s(14) : s(20);
			var padY = isNeutral ? s(10) : s(12);
			var barW = s(6);
			var innerGap = isNeutral ? s(10) : s(14);
			var compactPill = isOk || isDisarmed || isNeutral;
			tfPromptStatus.wordWrap = false;
			setText(tfPromptStatus, statusText, fOs, s(21), col, 0.98);
			var minW = isNeutral ? s(60) : (compactPill ? s(72) : s(260));
			var needW = tfPromptStatus.textWidth + padX * 2 + barW + innerGap + (isNeutral ? s(0) : (compactPill ? s(2) : s(12)));
			var curW = Math.min(cardW, Math.max(minW, needW));
			if (!compactPill && needW > cardW) {
				tfPromptStatus.wordWrap = true;
				tfPromptStatus.width = curW - padX * 2 - barW - innerGap;
				setText(tfPromptStatus, statusText, fOs, s(21), col, 0.98);
			}
			var curX = rightEdge - s(128) - curW;

			var contentH = Math.max(s(28), tfPromptStatus.textHeight + s(4));
			var cardH = padY * 2 + contentH;
			var cardY = curBottom - cardH;

			g.lineStyle(s(1.2), borderCol, 0.55);
			g.beginFill(bgCol, bgAlp);
			g.drawRoundRect(curX, cardY, curW, cardH, rad);
			g.endFill();
			g.lineStyle();

			var barH = Math.min(s(28), contentH);
			g.beginFill(barCol, 1.0);
			g.drawRoundRect(curX + padX, cardY + (cardH - barH) * 0.5, barW, barH, s(3));
			g.endFill();

			tfPromptStatus.x = curX + padX + barW + innerGap;
			tfPromptStatus.y = cardY + (cardH - tfPromptStatus.textHeight) * 0.48;
			curBottom = cardY - gap;
		}

		if (infoText != "") {
			var padX = s(20);
			var padY = s(12);
			var barW = s(5);
			var innerGap = s(14);
			tfPromptInfo.wordWrap = false;
			setText(tfPromptInfo, infoText, fOs, s(19.5), COL_WHITE, 0.94);
			var maxInfoW = s(760);
			var needInfoW = tfPromptInfo.textWidth + padX * 2 + barW + innerGap + s(12);
			var curInfoW = Math.min(maxInfoW, Math.max(s(420), needInfoW));
			if (needInfoW > maxInfoW) {
				tfPromptInfo.wordWrap = true;
				tfPromptInfo.width = curInfoW - padX * 2 - barW - innerGap;
				setText(tfPromptInfo, infoText, fOs, s(19.5), COL_WHITE, 0.94);
			}
			var curInfoX = rightEdge - s(128) - curInfoW;
			var contentH = Math.max(s(26), tfPromptInfo.textHeight + s(4));
			var cardH = padY * 2 + contentH;
			var cardY = curBottom - cardH;

			g.lineStyle(s(1.0), 0x22D3EE, 0.35);
			g.beginFill(COL_CARD_DARK, 0.90);
			g.drawRoundRect(curInfoX, cardY, curInfoW, cardH, rad);
			g.endFill();
			g.lineStyle();

			var barH = Math.min(s(26), contentH);
			g.beginFill(0x22D3EE, 0.9);
			g.drawRoundRect(curInfoX + padX, cardY + (cardH - barH) * 0.5, barW, barH, s(3));
			g.endFill();

			tfPromptInfo.x = curInfoX + padX + barW + innerGap;
			tfPromptInfo.y = cardY + (cardH - tfPromptInfo.textHeight) * 0.48;
		}
	}

	function drawBottomLeft(g:Graphics, leftBase:Float, botEdge:Float) {
		var x = leftBase + s(88);
		var yBot = botEdge - s(50);

		// #15 Mode Badge (78x64)
		var mShapes = switch (modeStr) {
			case "S": DjiIcons.MODE_S;
			case "M": DjiIcons.MODE_M;
			default: DjiIcons.MODE_N;
		};
		var badgeW = s(78);
		var badgeH = s(64);
		if (modeStr == "C") {
			// Camera mode's Cine speed: no icon of DJI's own, so its letter where the badge goes
			setText(tfModeC, "C", fEbi, s(60), COL_WHITE);
			tfModeC.x = x + (badgeW - tfModeC.textWidth) * 0.5;
			tfModeC.y = yBot - badgeH * 0.5 - tfModeC.textHeight * 0.52;
		} else {
			DjiIcons.draw(g, mShapes, x, yBot - badgeH, badgeW / 64.0, COL_WHITE, 0.92);
		}
		x += badgeW + s(4) + s(44);

		// #14 Telemetry: H column then D column (48px gap)
		x = drawTelemCol(x, yBot, tfVs, tfHLabel, tfHVal, vsStr, "H", altStr);
		x += s(48);
		x = drawTelemCol(x, yBot, tfHs, tfDLabel, tfDVal, hsStr, "D", distStr);

		// #13 Ground Distance (< 10m)
		if (groundStr != "") {
			x += s(42);
			var gw = s(20);
			var gh = s(30);
			var gY = yBot - s(2) - gh;
			DjiIcons.draw(g, DjiIcons.GROUND_ARROW, x, gY, gw / 22.0, COL_WHITE, 1.0);
			setText(tfGround, groundStr, fEbi, s(38), COL_WHITE);
			tfGround.x = x + gw + s(10);
			tfGround.y = yBot - s(2) - tfGround.textHeight + s(5);
		}
	}

	function drawTelemCol(x:Float, yBot:Float, tfSub:TextField, tfLbl:TextField, tfVal:TextField, subStr:String, lblStr:String, valStr:String):Float {
		setText(tfLbl, lblStr, fEbi, s(39), COL_WHITE);
		setText(tfVal, valStr, fEbi, s(39), COL_WHITE);
		setText(tfSub, subStr, fBi, s(27), COL_WHITE);

		var lblW = tfLbl.textWidth;
		var valW = tfVal.textWidth;
		var mainW = lblW + s(16) + valW;
		var subW = tfSub.textWidth;
		var colW = Math.max(mainW, subW);

		var mainTop = yBot - tfVal.textHeight + s(5);
		tfLbl.x = x + (colW - mainW);
		tfLbl.y = mainTop;
		tfVal.x = tfLbl.x + lblW + s(16);
		tfVal.y = mainTop;

		tfSub.x = x + colW - subW;
		tfSub.y = mainTop - s(6) - tfSub.textHeight + s(6);
		return x + colW;
	}

	function drawBottomRight(g:Graphics, rightEdge:Float, botEdge:Float) {
		var rX = rightEdge - s(88);
		var cy = botEdge - s(52) - s(22); // Centered around 44px battery height
		var gap = s(26);

		// #6 Goggles Battery (rightmost)
		setText(tfGogBatt, gogglesBattStr, fEbi, s(34), COL_WHITE);
		var gTextW = tfGogBatt.textWidth;
		tfGogBatt.x = rX - gTextW - s(3);
		tfGogBatt.y = cy - tfGogBatt.textHeight * 0.52;

		var gogW = s(58);
		var gogH = s(33);
		var gogX = tfGogBatt.x - s(11) - gogW;
		DjiIcons.draw(g, DjiIcons.GOGGLES, gogX, cy - gogH * 0.5, gogW / 186.0, COL_WHITE, 1.0);
		rX = gogX - (isO4 ? 0 : s(4)) - gap;

		// #7 GNSS + #8 Vision (Avata 2 only)
		if (!isO4) {
			var antW = s(42);
			var antH = s(40);
			var gnssCol = gnssCount < 6 ? COL_GNSS_RED : (gnssCount <= 10 ? COL_ORANGE : COL_WHITE);
			var arcsCol = gnssCount < 6 ? COL_GNSS_DARK_RED : gnssCol;

			setText(tfGnss, Std.string(gnssCount), fEbi, s(20), gnssCol);
			var padR = s(38);
			var gnssLeft = rX - (antW + padR);
			DjiIcons.draw(g, DjiIcons.ANT_DISH, gnssLeft, cy - antH * 0.5, antW / 86.0, gnssCol, 1.0);
			DjiIcons.draw(g, DjiIcons.ANT_ARCS, gnssLeft, cy - antH * 0.5, antW / 86.0, arcsCol, 1.0);
			tfGnss.x = gnssLeft + antW + s(2);
			tfGnss.y = cy - antH * 0.5 - s(4);
			rX = gnssLeft - gap;

			// #8 Vision System (54x40)
			var visW = s(54);
			var visH = s(40);
			var visX = rX - visW;
			var visCol = visionState == "warn" ? COL_RED : (visionState == "off" ? COL_GRAY : COL_WHITE);
			DjiIcons.draw(g, DjiIcons.VISION, visX, cy - visH * 0.5, visW / 46.0, visCol, 1.0);
			rX = visX - gap;
		}

		// #9 Bitrate (24 / Mbps stacked centered)
		setText(tfBitrateNum, bitrateStr, fEbi, s(27), COL_WHITE);
		setText(tfBitrateUnit, "Mbps", fBi, s(16), COL_WHITE);
		var bitW = Math.max(tfBitrateNum.textWidth, tfBitrateUnit.textWidth);
		var bitLeft = rX - bitW;
		var bitTotalH = tfBitrateNum.textHeight + tfBitrateUnit.textHeight - s(6);
		var bitTop = cy - bitTotalH * 0.52;
		tfBitrateNum.x = bitLeft + (bitW - tfBitrateNum.textWidth) * 0.5;
		tfBitrateNum.y = bitTop;
		tfBitrateUnit.x = bitLeft + (bitW - tfBitrateUnit.textWidth) * 0.5;
		tfBitrateUnit.y = bitTop + tfBitrateNum.textHeight - s(7);
		rX = bitLeft - gap;

		// #10 RC & HD Signal
		rX = drawSignalStack(g, rX, cy);
		rX -= gap;

		if (isO4) {
			rX -= s(6);
			setText(tfO4Volts, battStr, fEbi, s(36), COL_WHITE);
			var vw = tfO4Volts.textWidth;
			tfO4Volts.x = rX - vw - s(2);
			tfO4Volts.y = cy - tfO4Volts.textHeight * 0.52;
			var cW = s(26);
			var cH = s(28);
			DjiIcons.draw(g, DjiIcons.O4_CRAFT, tfO4Volts.x - s(14) - cW, cy - cH * 0.5, cW / 24.0, COL_WHITE, 1.0);
		} else {
			// #11 Flight Time
			rX -= s(4);
			setText(tfFlightTime, flightTimeStr, fEbi, s(37), COL_WHITE);
			tfFlightTime.x = rX - tfFlightTime.textWidth - s(2);
			tfFlightTime.y = cy - tfFlightTime.textHeight * 0.52;
			rX = tfFlightTime.x - gap;

			// #12 AC Battery (82x44)
			var bW = s(82);
			var bH = s(44);
			var bX = rX - bW;
			var bY = cy - bH * 0.5;
			var bScale = bW / 99.0;

			var fillCol = battState == 2 ? COL_RED : (battState == 1 ? COL_ORANGE : COL_BATT_FILL);
			var fillAlp = battState == 0 ? 0.85 : 0.95;
			var pctF = Math.max(0.0, Math.min(100.0, battPct)) / 100.0;
			var innerW = 73.15 * pctF * bScale;
			if (innerW > 0.5) {
				var rad = Math.min(4.0 * bScale, innerW * 0.5);
				g.beginFill(fillCol, fillAlp);
				g.drawRoundRect(bX + 9.42 * bScale, bY + 9.42 * bScale, innerW, 33.92 * bScale, rad * 2);
				g.endFill();
			}
			DjiIcons.draw(g, DjiIcons.BAT_FRAME, bX, bY, bScale, COL_WHITE, 1.0);

			setText(tfBattPct, battStr, fEbi, s(24), COL_WHITE);
			tfBattPct.x = bX + ((82 - 9) * sc - tfBattPct.textWidth) * 0.5 - s(1);
			tfBattPct.y = cy - tfBattPct.textHeight * 0.52;
		}
	}

	function drawSignalStack(g:Graphics, rX:Float, cy:Float):Float {
		var tagW = s(24);
		var barGap = s(8);
		var barsW = s(34);
		var barsH = s(18);
		var rowH = Math.max(barsH, s(20));
		var rowGap = s(5);
		var totalW = tagW + barGap + barsW;
		var x = rX - totalW;
		var topY = cy - (rowH * 2 + rowGap) * 0.5;

		drawSignalRow(g, x, topY, rowH, tagW, barGap, barsW, barsH, "RC", tfRcTag, rcLevel);
		drawSignalRow(g, x, topY + rowH + rowGap, rowH, tagW, barGap, barsW, barsH, "HD", tfHdTag, hdLevel);
		return x;
	}

	function drawSignalRow(g:Graphics, x:Float, y:Float, rowH:Float, tagW:Float, barGap:Float, barsW:Float, barsH:Float, label:String, tfTag:TextField, level:Int) {
		var disconn = level <= 0;
		setText(tfTag, label, fBi, s(18), COL_WHITE, disconn ? 0.62 : 1.0);
		tfTag.x = x;
		tfTag.y = y + (rowH - tfTag.textHeight) * 0.5;

		var bx0 = x + tagW + barGap;
		var by0 = y + (rowH - barsH) * 0.5;
		if (disconn) {
			var dw = s(6.8);
			var dh = s(2.8);
			var dgap = s(2.0);
			var dy = y + (rowH - dh) * 0.5;
			for (i in 0...4) {
				g.beginFill(COL_WHITE, 0.72);
				g.drawRoundRect(bx0 + i * (dw + dgap), dy, dw, dh, s(1));
				g.endFill();
			}
		} else {
			var activeCol = level == 1 ? COL_RED : (level == 2 ? COL_ORANGE : COL_WHITE);
			var barScale = barsW / 34.0;
			for (i in 0...4) {
				var active = i < level;
				DjiIcons.draw(g, DjiIcons.SIG_BARS[i], bx0, by0, barScale, active ? activeCol : COL_WHITE, active ? 1.0 : 0.28);
			}
		}
	}
}
