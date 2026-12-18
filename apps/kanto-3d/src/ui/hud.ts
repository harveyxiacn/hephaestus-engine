import {
  getAllSpecies,
  getMove,
  getSpecies,
  STONE_LABELS,
  TYPE_COLORS,
  TYPE_LABELS,
  type CreatureInstance,
  type ElementType,
  type EvolutionStone,
  type Inventory,
} from '../data/adapter';
import type { WeatherMode } from '../engine/renderer';
import {
  TELEPORT_POINTS,
  ZONE_META,
  type InteractableHint,
  type KantoZoneId,
  type TeleportId,
} from '../world/kantoWorld';
import type { FloatingDamageEvent } from '../battle/battleScene';

export type ActiveModal = 'none' | 'oak' | 'party' | 'pokedex' | 'mart';

export interface HudActions {
  onSelectStarter: (speciesId: number) => void;
  onSelectAllStarters: () => void;
  onSetWeather: (mode: WeatherMode) => void;
  onTeleport: (id: TeleportId) => void;
  onInteract: () => void;
  onBattleMove: (slotIndex: number) => void;
  onThrowBall: () => void;
  onSwitchMon: (partyIndex: number) => void;
  onRunAway: () => void;
  onSetLead: (partyIndex: number) => void;
  onEvolveMon: (partyIndex: number, targetSpeciesId: number, stone?: EvolutionStone) => void;
  onUsePotion: (partyIndex: number) => void;
  onRestockMart: () => void;
  onTestBattleSpecies: (speciesId: number) => void;
}

export interface HudSnapshot {
  mode: 'explore' | 'battle';
  zone: KantoZoneId;
  weather: WeatherMode;
  interactable: InteractableHint | null;
  party: CreatureInstance[];
  inventory: Inventory;
  caughtSpecies: Set<number>;
  seenSpecies: Set<number>;
  battleBusy: boolean;
  battlePlayerMon: CreatureInstance | null;
  battleEnemyMon: CreatureInstance | null;
  bannerText: string;
  bannerColor: string;
  switchDrawerOpen: boolean;
}

function renderTypePills(types: ElementType[]): string {
  return types
    .map(
      (t) =>
        `<span class="type-pill" style="background:${TYPE_COLORS[t]}">${TYPE_LABELS[t]}</span>`,
    )
    .join('');
}

function hpClass(hp: number, maxHp: number): string {
  const ratio = maxHp > 0 ? hp / maxHp : 0;
  if (ratio <= 0.25) return 'low';
  if (ratio <= 0.55) return 'warn';
  return '';
}

export class KantoHUD {
  private readonly screenTintEl: HTMLDivElement;
  private readonly layerEl: HTMLDivElement;
  private readonly toastEl: HTMLDivElement;
  private readonly enemyBarEl: HTMLDivElement;

  public activeModal: ActiveModal = 'oak';
  public switchDrawerOpen = false;
  private dexFilter = '';

  constructor(
    private readonly root: HTMLElement,
    private readonly actions: HudActions,
  ) {
    this.screenTintEl = document.createElement('div');
    this.screenTintEl.className = 'screen-tint';

    this.layerEl = document.createElement('div');
    this.toastEl = document.createElement('div');
    this.toastEl.className = 'toast-stack';

    this.enemyBarEl = document.createElement('div');
    this.enemyBarEl.className = 'world-hp-bar';
    this.enemyBarEl.style.display = 'none';

    this.root.append(this.screenTintEl, this.layerEl, this.enemyBarEl, this.toastEl);
  }

  public setScreenTint(colorCss: string | null): void {
    this.screenTintEl.style.backgroundColor = colorCss ?? 'transparent';
  }

  public pushToast(msg: string): void {
    const item = document.createElement('div');
    item.className = 'toast-item';
    item.textContent = msg;
    this.toastEl.prepend(item);
    setTimeout(() => item.remove(), 3400);
  }

  public spawnDamagePopup(ev: FloatingDamageEvent): void {
    const el = document.createElement('div');
    el.className = `damage-popup${ev.isCrit ? ' crit' : ''}`;
    el.style.left = `${ev.screenX}px`;
    el.style.top = `${ev.screenY}px`;
    el.style.color = ev.color;
    el.textContent = ev.text;
    this.root.appendChild(el);
    setTimeout(() => el.remove(), 950);
  }

  public updateEnemyWorldBar(
    pos: { x: number; y: number } | null,
    enemyMon: CreatureInstance | null,
  ): void {
    if (!pos || !enemyMon) {
      this.enemyBarEl.style.display = 'none';
      return;
    }
    const sp = getSpecies(enemyMon.speciesId);
    const pct = Math.max(0, Math.min(100, (enemyMon.hp / Math.max(1, enemyMon.maxHp)) * 100));
    this.enemyBarEl.style.display = 'block';
    this.enemyBarEl.style.left = `${pos.x}px`;
    this.enemyBarEl.style.top = `${pos.y}px`;
    this.enemyBarEl.innerHTML = `
      <div class="hp-header">
        <span>野生 ${sp.name}</span>
        <span style="color:#94a3b8">Lv.${enemyMon.level}</span>
      </div>
      <div style="margin-bottom:5px">${renderTypePills(sp.types)}</div>
      <div class="hp-track"><div class="hp-fill ${hpClass(enemyMon.hp, enemyMon.maxHp)}" style="width:${pct}%"></div></div>
      <div style="font-size:10px;color:#94a3b8;margin-top:3px;text-align:right">HP ${enemyMon.hp} / ${enemyMon.maxHp}</div>
    `;
  }

  public render(snap: HudSnapshot): void {
    if (snap.mode === 'explore') {
      this.enemyBarEl.style.display = 'none';
      this.layerEl.innerHTML = this.renderExploreHud(snap) + this.renderModal(snap);
    } else {
      this.layerEl.innerHTML = this.renderBattleHud(snap);
    }
    this.bindHandlers(snap);
  }

  private renderExploreHud(snap: HudSnapshot): string {
    const z = ZONE_META[snap.zone];
    const weatherBtns: Array<[WeatherMode, string]> = [
      ['day', '晴朗白昼'],
      ['dusk', '温暖黄昏'],
      ['rain', '电影雨夜'],
    ];
    const teleports: TeleportId[] = ['pallet', 'oak_lab', 'route1_grass', 'viridian'];

    const interactHtml = snap.interactable
      ? `<div class="interact-prompt hud-interactive" data-act="interact">
           <span class="key-cap">${snap.interactable.key}</span>
           <span>${snap.interactable.label}</span>
         </div>`
      : '';

    return `
      <div class="top-left-zone">
        <div class="zone-title">${z.name}</div>
        <div class="zone-objective">${z.subtitle}</div>
      </div>

      <div class="top-right-controls hud-interactive">
        <div class="control-row">
          ${weatherBtns
            .map(
              ([m, label]) =>
                `<button class="hud-btn ${snap.weather === m ? 'active' : ''}" data-weather="${m}">${label}</button>`,
            )
            .join('')}
        </div>
        <div class="control-row">
          ${teleports
            .map(
              (id) =>
                `<button class="hud-btn" data-tp="${id}">传送 · ${TELEPORT_POINTS[id].label}</button>`,
            )
            .join('')}
        </div>
        <div class="control-row">
          <button class="hud-btn gold" data-modal="party">队伍 / 进化 (${snap.party.length})</button>
          <button class="hud-btn" data-modal="pokedex">151 图鉴 (${snap.caughtSpecies.size}/151)</button>
        </div>
      </div>

      ${interactHtml}

      <div class="keybind-strip">
        <span><b>WASD / 方向键</b> 移动</span>
        <span><b>鼠标拖拽</b> 旋转视角</span>
        <span><b>F</b> 草丛遇怪</span>
        <span><b>E</b> 建筑交互</span>
        <span><b>P</b> 队伍与进化</span>
      </div>
    `;
  }

  private renderBattleHud(snap: HudSnapshot): string {
    const pMon = snap.battlePlayerMon;
    const bannerHtml = snap.bannerText
      ? `<div class="battle-banner" style="border-bottom-color:${snap.bannerColor}"><span>${snap.bannerText}</span></div>`
      : '';

    if (!pMon) return bannerHtml;

    const pSp = getSpecies(pMon.speciesId);
    const hpPct = Math.max(0, Math.min(100, (pMon.hp / Math.max(1, pMon.maxHp)) * 100));
    const expPct = Math.max(0, Math.min(100, (pMon.exp / Math.max(1, pMon.nextLevelExp)) * 100));
    const keys = ['X', 'A', 'Y', 'B'];

    const movesHtml = pMon.moves
      .map((slot, idx) => {
        const m = getMove(slot.moveId);
        const col = TYPE_COLORS[m.type];
        return `
          <button class="move-btn hud-interactive" data-move="${idx}" style="border-left-color:${col}" ${snap.battleBusy || slot.pp <= 0 ? 'disabled' : ''}>
            <div class="move-btn-inner">
              <div class="move-top">
                <span>${m.name}</span>
                <span class="key-cap" style="background:${col}">${keys[idx] ?? idx + 1}</span>
              </div>
              <div class="move-meta">
                <span>${TYPE_LABELS[m.type]} · 威力 ${m.power}</span>
                <span>PP ${slot.pp}/${slot.maxPp}</span>
              </div>
            </div>
          </button>
        `;
      })
      .join('');

    const switchDrawerHtml = this.switchDrawerOpen
      ? `<div class="switch-drawer hud-interactive">
           <div style="font-size:12px;font-weight:700;color:#94a3b8;margin-bottom:4px">换人轮盘 · 选择出战伙伴</div>
           ${snap.party
             .map((mon, idx) => {
               const sp = getSpecies(mon.speciesId);
               const isCurrent = mon.uid === pMon.uid;
               return `
                 <button class="hud-btn ${isCurrent ? 'active' : ''}" data-switch="${idx}" ${isCurrent || mon.hp <= 0 ? 'disabled' : ''}>
                   <span>${sp.name} Lv.${mon.level}</span>
                   <span style="margin-left:auto;color:#94a3b8">HP ${mon.hp}/${mon.maxHp}</span>
                 </button>
               `;
             })
             .join('')}
         </div>`
      : '';

    return `
      ${bannerHtml}

      <div class="battle-player-card">
        <div class="hp-header">
          <span style="font-size:15px">${pSp.name}</span>
          <span style="color:#facc15">Lv.${pMon.level}</span>
        </div>
        <div style="margin-bottom:7px">${renderTypePills(pSp.types)}</div>
        <div class="hp-track"><div class="hp-fill ${hpClass(pMon.hp, pMon.maxHp)}" style="width:${hpPct}%"></div></div>
        <div style="display:flex;justify-content:space-between;font-size:11px;color:#94a3b8;margin-top:4px">
          <span>HP ${pMon.hp} / ${pMon.maxHp}</span>
          <span>EXP ${pMon.exp}/${pMon.nextLevelExp}</span>
        </div>
        <div class="exp-track"><div class="exp-fill" style="width:${expPct}%"></div></div>
      </div>

      ${switchDrawerHtml}

      <div class="battle-deck">
        <div class="move-grid">${movesHtml}</div>
        <div class="action-row">
          <button class="action-btn capture hud-interactive" data-act="capture" ${snap.battleBusy || snap.inventory.pokeBalls <= 0 ? 'disabled' : ''}>
            <span><b class="key-cap" style="background:#ef4444;color:#fff">C</b> 投掷精灵球 (${snap.inventory.pokeBalls})</span>
          </button>
          <button class="action-btn hud-interactive" data-act="toggle-switch" ${snap.battleBusy ? 'disabled' : ''}>
            <span><b class="key-cap">R</b> 换人轮盘</span>
          </button>
          <button class="action-btn hud-interactive" data-act="run" ${snap.battleBusy ? 'disabled' : ''}>
            <span><b class="key-cap" style="background:#64748b;color:#fff">Esc</b> 逃跑</span>
          </button>
        </div>
      </div>
    `;
  }

  private renderModal(snap: HudSnapshot): string {
    if (this.activeModal === 'none') return '';

    if (this.activeModal === 'oak') {
      const starters = [25, 4, 7, 1].map((id) => getSpecies(id));
      return `
        <div class="modal-backdrop hud-interactive">
          <div class="modal-card">
            <div class="modal-header">
              <div class="modal-title">大木博士研究所 · 关都冒险启程</div>
              ${snap.party.length > 0 ? '<button class="hud-btn" data-close-modal="1">关闭</button>' : ''}
            </div>
            <div class="modal-sub">
              「欢迎来到次世代 3D 关都世界！我是大木博士。桌上的精灵球里住着你的第一只伙伴——挑选一只踏上真新镇 → 1 号道路 → 常磐市的传奇之旅吧！」
            </div>
            <div class="starter-grid">
              ${starters
                .map(
                  (sp) => `
                  <button class="starter-card" data-starter="${sp.id}">
                    <div style="font-size:16px;font-weight:800;margin-bottom:6px">${sp.name}</div>
                    <div style="margin-bottom:8px">${renderTypePills(sp.types)}</div>
                    <div style="font-size:11px;color:#94a3b8;line-height:1.5">${sp.description}</div>
                  </button>
                `,
                )
                .join('')}
            </div>
            <div style="display:flex;justify-content:space-between;align-items:center;gap:12px;flex-wrap:wrap">
              <span style="font-size:12px;color:#94a3b8">提示：选择任意初始伙伴后，它会在真新镇实时跟随你奔跑！</span>
              <button class="hud-btn gold" data-all-starters="1">全员集结（测试模式 · 4 只全收入队）</button>
            </div>
          </div>
        </div>
      `;
    }

    if (this.activeModal === 'party') {
      const stonesSummary = (Object.keys(snap.inventory.stones) as EvolutionStone[])
        .map((k) => `${STONE_LABELS[k]}×${snap.inventory.stones[k]}`)
        .join(' · ');

      return `
        <div class="modal-backdrop hud-interactive">
          <div class="modal-card">
            <div class="modal-header">
              <div class="modal-title">同行队伍与白光进化中心</div>
              <button class="hud-btn" data-close-modal="1">关闭</button>
            </div>
            <div class="modal-sub">
              精灵球：<b>${snap.inventory.pokeBalls}</b> · 伤药：<b>${snap.inventory.potions}</b> · 进化石：${stonesSummary}
            </div>
            <div class="party-list">
              ${snap.party
                .map((mon, idx) => {
                  const sp = getSpecies(mon.speciesId);
                  const hpPct = Math.round((mon.hp / Math.max(1, mon.maxHp)) * 100);
                  const evoBtns = sp.evolutions
                    .map((ev) => {
                      const target = getSpecies(ev.targetId);
                      if (ev.stone) {
                        const count = snap.inventory.stones[ev.stone];
                        return `<button class="hud-btn gold" data-evolve-idx="${idx}" data-evolve-target="${ev.targetId}" data-evolve-stone="${ev.stone}" ${count <= 0 ? 'disabled' : ''}>使用${STONE_LABELS[ev.stone]} → ${target.name}</button>`;
                      }
                      return `<button class="hud-btn gold" data-evolve-idx="${idx}" data-evolve-target="${ev.targetId}">白光进化 → ${target.name}</button>`;
                    })
                    .join('');

                  return `
                    <div class="party-item ${idx === 0 ? 'lead' : ''}">
                      <div style="display:flex;justify-content:space-between;align-items:center">
                        <div>
                          <b>${sp.name}</b> <span style="color:#facc15;font-size:12px">Lv.${mon.level}</span>
                          ${idx === 0 ? '<span class="type-pill" style="background:#facc15;margin-left:6px">尾随队长</span>' : ''}
                        </div>
                        <div>${renderTypePills(sp.types)}</div>
                      </div>
                      <div class="hp-track"><div class="hp-fill ${hpClass(mon.hp, mon.maxHp)}" style="width:${hpPct}%"></div></div>
                      <div style="font-size:11px;color:#94a3b8">HP ${mon.hp}/${mon.maxHp} · 攻击 ${mon.atk} · 特攻 ${mon.spa} · 速度 ${mon.spe}</div>
                      <div style="display:flex;gap:6px;flex-wrap:wrap;margin-top:4px">
                        ${idx !== 0 ? `<button class="hud-btn" data-set-lead="${idx}">设为尾随队长</button>` : ''}
                        ${mon.hp < mon.maxHp && snap.inventory.potions > 0 ? `<button class="hud-btn" data-potion="${idx}">使用伤药</button>` : ''}
                        ${evoBtns}
                      </div>
                    </div>
                  `;
                })
                .join('')}
            </div>
          </div>
        </div>
      `;
    }

    if (this.activeModal === 'pokedex') {
      const q = this.dexFilter.trim().toLowerCase();
      const list = getAllSpecies().filter(
        (s) =>
          !q ||
          s.name.toLowerCase().includes(q) ||
          s.nameEn.toLowerCase().includes(q) ||
          String(s.id).includes(q),
      );
      return `
        <div class="modal-backdrop hud-interactive">
          <div class="modal-card">
            <div class="modal-header">
              <div class="modal-title">关都 151 图鉴 · 已收服 ${snap.caughtSpecies.size} / 151</div>
              <button class="hud-btn" data-close-modal="1">关闭</button>
            </div>
            <input class="dex-search" id="dex-search-input" placeholder="搜索编号、中文名或英文名（例如：喷火龙 / 25 / Mewtwo）..." value="${this.dexFilter}" />
            <div class="dex-grid">
              ${list
                .map((sp) => {
                  const caught = snap.caughtSpecies.has(sp.id);
                  return `
                    <div class="dex-card">
                      <div style="display:flex;justify-content:space-between;font-size:12px">
                        <b>#${String(sp.id).padStart(3, '0')} ${sp.name}</b>
                        <span style="color:${caught ? '#4ade80' : '#64748b'}">${caught ? '已收服' : '图鉴档案'}</span>
                      </div>
                      <div>${renderTypePills(sp.types)}</div>
                      <div style="font-size:11px;color:#94a3b8;line-height:1.4">${sp.description}</div>
                      <button class="hud-btn" style="margin-top:auto" data-test-battle="${sp.id}">3D 遭遇切磋</button>
                    </div>
                  `;
                })
                .join('')}
            </div>
          </div>
        </div>
      `;
    }

    if (this.activeModal === 'mart') {
      return `
        <div class="modal-backdrop hud-interactive">
          <div class="modal-card" style="max-width:520px">
            <div class="modal-header">
              <div class="modal-title">常磐市 · 友好商店</div>
              <button class="hud-btn" data-close-modal="1">关闭</button>
            </div>
            <div class="modal-sub">
              欢迎光临常磐市友好商店！我们为出发探索关都的训练家提供免费补给包：内含 <b>精灵球 ×10</b>、<b>伤药 ×5</b> 以及全套 <b>火/水/雷/叶进化石各 ×2</b>！
            </div>
            <button class="hud-btn gold" style="width:100%;justify-content:center;padding:12px" data-restock-mart="1">
              一键补给精灵球与全套进化石
            </button>
          </div>
        </div>
      `;
    }

    return '';
  }

  private bindHandlers(snap: HudSnapshot): void {
    this.layerEl.querySelectorAll<HTMLElement>('[data-weather]').forEach((el) => {
      el.onclick = () => this.actions.onSetWeather(el.dataset['weather'] as WeatherMode);
    });
    this.layerEl.querySelectorAll<HTMLElement>('[data-tp]').forEach((el) => {
      el.onclick = () => this.actions.onTeleport(el.dataset['tp'] as TeleportId);
    });
    this.layerEl.querySelectorAll<HTMLElement>('[data-modal]').forEach((el) => {
      el.onclick = () => {
        this.activeModal = el.dataset['modal'] as ActiveModal;
        this.render(snap);
      };
    });
    this.layerEl.querySelectorAll<HTMLElement>('[data-close-modal]').forEach((el) => {
      el.onclick = () => {
        this.activeModal = 'none';
        this.render(snap);
      };
    });
    this.layerEl.querySelectorAll<HTMLElement>('[data-starter]').forEach((el) => {
      el.onclick = () => {
        this.activeModal = 'none';
        this.actions.onSelectStarter(Number(el.dataset['starter']));
      };
    });
    this.layerEl.querySelectorAll<HTMLElement>('[data-all-starters]').forEach((el) => {
      el.onclick = () => {
        this.activeModal = 'none';
        this.actions.onSelectAllStarters();
      };
    });
    this.layerEl.querySelectorAll<HTMLElement>('[data-act="interact"]').forEach((el) => {
      el.onclick = () => this.actions.onInteract();
    });
    this.layerEl.querySelectorAll<HTMLElement>('[data-move]').forEach((el) => {
      el.onclick = () => this.actions.onBattleMove(Number(el.dataset['move']));
    });
    this.layerEl.querySelectorAll<HTMLElement>('[data-act="capture"]').forEach((el) => {
      el.onclick = () => this.actions.onThrowBall();
    });
    this.layerEl.querySelectorAll<HTMLElement>('[data-act="toggle-switch"]').forEach((el) => {
      el.onclick = () => {
        this.switchDrawerOpen = !this.switchDrawerOpen;
        this.render(snap);
      };
    });
    this.layerEl.querySelectorAll<HTMLElement>('[data-switch]').forEach((el) => {
      el.onclick = () => {
        this.switchDrawerOpen = false;
        this.actions.onSwitchMon(Number(el.dataset['switch']));
      };
    });
    this.layerEl.querySelectorAll<HTMLElement>('[data-act="run"]').forEach((el) => {
      el.onclick = () => this.actions.onRunAway();
    });
    this.layerEl.querySelectorAll<HTMLElement>('[data-set-lead]').forEach((el) => {
      el.onclick = () => this.actions.onSetLead(Number(el.dataset['setLead']));
    });
    this.layerEl.querySelectorAll<HTMLElement>('[data-potion]').forEach((el) => {
      el.onclick = () => this.actions.onUsePotion(Number(el.dataset['potion']));
    });
    this.layerEl.querySelectorAll<HTMLElement>('[data-evolve-idx]').forEach((el) => {
      el.onclick = () => {
        const idx = Number(el.dataset['evolveIdx']);
        const targetId = Number(el.dataset['evolveTarget']);
        const stone = el.dataset['evolveStone'] as EvolutionStone | undefined;
        this.activeModal = 'none';
        this.actions.onEvolveMon(idx, targetId, stone);
      };
    });
    this.layerEl.querySelectorAll<HTMLElement>('[data-restock-mart]').forEach((el) => {
      el.onclick = () => {
        this.activeModal = 'none';
        this.actions.onRestockMart();
      };
    });
    this.layerEl.querySelectorAll<HTMLElement>('[data-test-battle]').forEach((el) => {
      el.onclick = () => {
        this.activeModal = 'none';
        this.actions.onTestBattleSpecies(Number(el.dataset['testBattle']));
      };
    });

    const searchInput = this.layerEl.querySelector<HTMLInputElement>('#dex-search-input');
    if (searchInput) {
      searchInput.oninput = () => {
        this.dexFilter = searchInput.value;
        const pos = searchInput.selectionStart ?? this.dexFilter.length;
        this.render(snap);
        const ref = this.layerEl.querySelector<HTMLInputElement>('#dex-search-input');
        ref?.focus();
        ref?.setSelectionRange(pos, pos);
      };
    }
  }
}
