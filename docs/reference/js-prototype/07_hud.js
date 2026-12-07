// 07_hud.js — DOM heads-up: formation cards, army strength, phase banner with the
// "Start battle" button, help, flash messages, level menu, victory
(function () {
  const U = (globalThis.URTS = globalThis.URTS || {});
  const C = U.CONFIG;

  const STATE_LABEL = { steady: "STEADY", wavering: "WAVERING", routing: "ROUTING" };
  const STATE_COLOR = { steady: "#8fd98f", wavering: "#ffb84d", routing: "#ff5b4d" };

  class HUD {
    // g: the game — { b, phase, paused, level, startBattle(), resume(), load(level), showMenu() }
    constructor(g) {
      this.g = g;
      const $ = (id) => document.getElementById(id);
      this.el = {
        cards: $("cards"), strength: $("strength"), banner: $("banner"), bannerText: $("bannerText"),
        startBtn: $("startBtn"), flash: $("flash"), help: $("help"), menu: $("menu"), victory: $("victory"),
        mustering: $("mustering"),
      };
      this.cards = [];
      this.cardKey = "";
      this.flashT = 0;
      this.t = 0;
      // the keys stay on screen on a computer; on a phone they are one tap away (H)
      this.helpVisible = window.innerWidth > 700;
      this.el.help.innerHTML = U.HELP.map((l) => `<div>${l}</div>`).join("");
      this.el.help.style.display = this.helpVisible ? "" : "none";
      this.el.startBtn.addEventListener("click", () => {
        if (g.phase === "deploy") g.startBattle();
        else if (g.paused) g.togglePause();
      });
      const again = $("againBtn"), toMenu = $("menuBtn");
      if (again) again.addEventListener("click", () => g.load(g.level));
      if (toMenu) toMenu.addEventListener("click", () => g.showMenu());
      // the level list is filled from the scenarios so the menu never drifts from the data
      const lv = $("levels");
      if (lv) {
        lv.innerHTML = "";
        U.SCENARIOS.forEach((sc, i) => {
          const b = document.createElement("button");
          b.className = "level"; b.dataset.level = String(i); b.setAttribute("data-ui", "");
          const n = document.createElement("span"); n.className = "lname"; n.textContent = sc.name;
          const s = document.createElement("span"); s.className = "lsub"; s.textContent = sc.sub;
          b.append(n, s);
          b.addEventListener("click", () => g.load(i));
          lv.appendChild(b);
        });
      }
      $("noglClose") && $("noglClose").addEventListener("click", () => g.showMenu());
    }

    toggleHelp() {
      this.helpVisible = !this.helpVisible;
      this.el.help.style.display = this.helpVisible ? "" : "none";
    }

    flash(msg) {
      this.el.flash.textContent = msg;
      this.el.flash.style.opacity = "1";
      this.flashT = 2.6;
    }

    // phase banner: deployment offers the start button; a paused battle offers resume
    setPhase(phase, paused) {
      const b = this.el.banner, t = this.el.bannerText, btn = this.el.startBtn;
      if (phase === "deploy") {
        b.style.display = "flex";
        t.textContent = "DEPLOYMENT · drag your blocks inside the red zone, right-drag sets a front";
        btn.textContent = "Start battle";
        btn.style.display = "";
        btn.classList.add("primary");
      } else if (phase === "battle" && paused) {
        b.style.display = "flex";
        t.textContent = "PAUSED · press P or the button to resume";
        btn.textContent = "Resume";
        btn.style.display = "";
        btn.classList.remove("primary");
      } else b.style.display = "none";
    }

    showMenu() {
      this.el.menu.style.display = "flex";
      this.el.victory.style.display = "none";
      this.setPhase("menu", false);
    }

    hideMenu() { this.el.menu.style.display = "none"; }

    mustering(text) { this.el.mustering.textContent = text; this.el.mustering.style.display = "block"; }
    clearMustering() { this.el.mustering.style.display = "none"; }

    showVictory(winner) {
      const v = this.el.victory;
      const col = winner === 0 ? "#ff8d80" : winner === 1 ? "#8da8ff" : "#d8d2b8";
      const msg = winner === 0 ? "THE FIELD IS YOURS" : winner === 1 ? "THE ARMY IS SHATTERED" : "MUTUAL RUIN";
      v.innerHTML = `<div class="vtitle" style="color:${col}">${msg}</div>
        <div class="vsub">press R to muster again, or</div>
        <div class="vbtns"><button id="againBtn" data-ui>Fight again</button><button id="menuBtn" data-ui>Choose a level</button></div>`;
      v.style.display = "flex";
      document.getElementById("againBtn").addEventListener("click", () => this.g.load(this.g.level));
      document.getElementById("menuBtn").addEventListener("click", () => this.g.showMenu());
      this.setPhase("over", false);
    }

    hideVictory() { this.el.victory.style.display = "none"; }

    // ---------------------------------------------------------------- cards
    refreshCards(sel, force) {
      const fns = [...(sel ? sel.formations : [])].slice(0, 6);
      const key = fns.map((f) => f.id + ":" + f.members.length).join(",") + (sel && sel.altMembers ? "|a" + sel.altMembers.size : "");
      if (force || key !== this.cardKey) {
        this.cardKey = key;
        this.el.cards.innerHTML = "";
        this.cards = fns.map((f) => {
          const col = "#" + f.army.color.toString(16).padStart(6, "0");
          const div = document.createElement("div");
          div.className = "card";
          div.style.borderColor = col;
          div.innerHTML = `<div class="cname"></div><div class="cglyph" style="color:${col}"></div>
            <div class="ccount"></div><div class="cstate"></div>
            <div class="bar"><i class="morale"></i></div><div class="bar"><i class="coh"></i></div>`;
          this.el.cards.appendChild(div);
          return { f, el: div, name: div.querySelector(".cname"), glyph: div.querySelector(".cglyph"), count: div.querySelector(".ccount"),
            state: div.querySelector(".cstate"), morale: div.querySelector(".morale"), coh: div.querySelector(".coh") };
        });
        if (sel && sel.altMembers && sel.altMembers.size) {
          const div = document.createElement("div");
          div.className = "card split";
          div.textContent = "split-select: " + sel.altMembers.size + " soldiers";
          this.el.cards.appendChild(div);
        }
      }
      for (const c of this.cards) {
        const f = c.f;
        c.name.textContent = f.name;
        c.glyph.textContent = U.TYPES[f.type].glyph;
        const n = f.members.length;
        const vet = n ? Math.round(f.members.reduce((a, m) => a + m.vet, 0) / n) : 0;
        const stam = n ? Math.round((f.members.reduce((a, m) => a + m.stamina, 0) / n) * 100) : 0;
        c.count.textContent = "×" + n + "  " + "»".repeat(vet) + "  ⚡" + stam + "%";
        c.state.textContent = STATE_LABEL[f.state] + " · " + U.cohLabel(f.cohesion);
        c.state.style.color = STATE_COLOR[f.state];
        c.morale.style.width = Math.max(0, Math.min(100, f.morale)) + "%";
        c.morale.style.background = f.morale > 60 ? "#8fd98f" : f.morale > 30 ? "#ffb84d" : "#ff5b4d";
        c.coh.style.width = Math.max(0, Math.min(100, f.cohesion)) + "%";
      }
    }

    tick(dt, sel) {
      if (this.flashT > 0) {
        this.flashT -= dt;
        this.el.flash.style.opacity = this.flashT <= 0 ? "0" : String(Math.min(1, this.flashT));
      }
      this.t += dt;
      if (this.t < 0.25) return;
      this.t = 0;
      const b = this.g.b;
      this.refreshCards(sel, false);
      if (!b) return;
      const r = b.armies[0].memberCount(), bl = b.armies[1].memberCount();
      this.el.strength.innerHTML = `<span class="red">♙ ${r}</span><span class="blue">♟ ${bl}</span>`;
    }
  }

  U.HUD = HUD;
})();
