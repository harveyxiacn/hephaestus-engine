import type { KantoZone, StoryChapter } from './types.js';
import type { RngFn } from './battleEngine.js';

/**
 * Classic Game Boy Red / Green / Yellow Kanto region zones and wild encounter tables.
 */
export const KANTO_ZONES: readonly KantoZone[] = [
  {
    id: 'pallet-town',
    nameZh: '真新镇',
    nameEn: 'Pallet Town',
    kind: 'town',
    descriptionZh: '宁静的白色起始之镇，大木博士的研究所坐落于南侧山丘上。',
    hasPokeCenter: false,
    hasPokeMart: false,
    recommendedLevel: 5,
    encounters: [],
    connectedZones: ['route-1'],
  },
  {
    id: 'route-1',
    nameZh: '1号道路',
    nameEn: 'Route 1',
    kind: 'route',
    descriptionZh: '连接真新镇与常磐市的林间乡道，草丛里栖息着温和的野生小精灵。',
    hasPokeCenter: false,
    hasPokeMart: false,
    recommendedLevel: 5,
    encounters: [
      { speciesId: 16, minLevel: 2, maxLevel: 5, weight: 45 }, // 波波
      { speciesId: 19, minLevel: 2, maxLevel: 4, weight: 35 }, // 小拉达
      { speciesId: 10, minLevel: 2, maxLevel: 4, weight: 10 }, // 绿毛虫
      { speciesId: 21, minLevel: 3, maxLevel: 5, weight: 10 }, // 烈雀
    ],
    connectedZones: ['pallet-town', 'viridian-city'],
  },
  {
    id: 'viridian-city',
    nameZh: '常磐市',
    nameEn: 'Viridian City',
    kind: 'town',
    descriptionZh: '永恒之绿的城市，拥有精灵中心、友好商店以及神秘紧锁的常磐道馆。',
    hasPokeCenter: true,
    hasPokeMart: true,
    badgeId: 'earth-badge',
    gymLeaderZh: '坂木',
    recommendedLevel: 7,
    encounters: [],
    connectedZones: ['route-1', 'viridian-forest', 'indigo-plateau'],
  },
  {
    id: 'viridian-forest',
    nameZh: '常磐森林',
    nameEn: 'Viridian Forest',
    kind: 'dungeon',
    descriptionZh: '枝叶遮天蔽日的自然迷宫，虫属性小精灵与稀有皮卡丘在此出没。',
    hasPokeCenter: false,
    hasPokeMart: false,
    recommendedLevel: 8,
    encounters: [
      { speciesId: 10, minLevel: 3, maxLevel: 6, weight: 35 }, // 绿毛虫
      { speciesId: 13, minLevel: 3, maxLevel: 6, weight: 30 }, // 独角虫
      { speciesId: 11, minLevel: 4, maxLevel: 6, weight: 15 }, // 铁甲蛹
      { speciesId: 14, minLevel: 4, maxLevel: 6, weight: 10 }, // 铁壳蛹
      { speciesId: 25, minLevel: 3, maxLevel: 5, weight: 10 }, // 皮卡丘
    ],
    connectedZones: ['viridian-city', 'pewter-city'],
  },
  {
    id: 'pewter-city',
    nameZh: '深灰市',
    nameEn: 'Pewter City',
    kind: 'gym',
    descriptionZh: '坐落在山脚的岩石之城，小刚主持的深灰道馆是训练家们的第一道试炼。',
    hasPokeCenter: true,
    hasPokeMart: true,
    badgeId: 'boulder-badge',
    gymLeaderZh: '小刚',
    recommendedLevel: 12,
    encounters: [],
    connectedZones: ['viridian-forest', 'mt-moon'],
  },
  {
    id: 'mt-moon',
    nameZh: '月见山',
    nameEn: 'Mt. Moon',
    kind: 'dungeon',
    descriptionZh: '传闻陨石坠落的幽暗洞窟，埋藏着古代化石与月之石。',
    hasPokeCenter: false,
    hasPokeMart: false,
    recommendedLevel: 14,
    encounters: [
      { speciesId: 41, minLevel: 7, maxLevel: 11, weight: 45 }, // 超音蝠
      { speciesId: 74, minLevel: 8, maxLevel: 10, weight: 25 }, // 小拳石
      { speciesId: 46, minLevel: 8, maxLevel: 10, weight: 20 }, // 派拉斯
      { speciesId: 35, minLevel: 8, maxLevel: 12, weight: 10 }, // 皮皮
    ],
    connectedZones: ['pewter-city', 'cerulean-city'],
  },
  {
    id: 'cerulean-city',
    nameZh: '华蓝市',
    nameEn: 'Cerulean City',
    kind: 'gym',
    descriptionZh: '被神秘蓝色水流环绕的城市，小霞的华蓝道馆以水属性战术著称。',
    hasPokeCenter: true,
    hasPokeMart: true,
    badgeId: 'cascade-badge',
    gymLeaderZh: '小霞',
    recommendedLevel: 19,
    encounters: [
      { speciesId: 54, minLevel: 12, maxLevel: 16, weight: 30 }, // 可达鸭
      { speciesId: 60, minLevel: 12, maxLevel: 15, weight: 30 }, // 蚊香蝌蚪
      { speciesId: 43, minLevel: 12, maxLevel: 15, weight: 25 }, // 走路草
      { speciesId: 63, minLevel: 10, maxLevel: 12, weight: 15 }, // 凯西
    ],
    connectedZones: ['mt-moon', 'vermilion-city', 'celadon-city'],
  },
  {
    id: 'vermilion-city',
    nameZh: '枯叶市',
    nameEn: 'Vermilion City',
    kind: 'gym',
    descriptionZh: '圣特安努号停靠的海港都市，马志士在此镇守雷电道馆。',
    hasPokeCenter: true,
    hasPokeMart: true,
    badgeId: 'thunder-badge',
    gymLeaderZh: '马志士',
    recommendedLevel: 24,
    encounters: [
      { speciesId: 50, minLevel: 15, maxLevel: 20, weight: 40 }, // 地鼠
      { speciesId: 100, minLevel: 16, maxLevel: 20, weight: 30 }, // 霹雳电球
      { speciesId: 81, minLevel: 16, maxLevel: 20, weight: 20 }, // 小磁怪
      { speciesId: 52, minLevel: 15, maxLevel: 18, weight: 10 }, // 喵喵
    ],
    connectedZones: ['cerulean-city', 'celadon-city', 'lavender-town'],
  },
  {
    id: 'celadon-city',
    nameZh: '玉虹市',
    nameEn: 'Celadon City',
    kind: 'gym',
    descriptionZh: '彩虹般繁华的商业大城，百货大楼出售火/水/雷/叶之石，莉佳在此主持草系道馆。',
    hasPokeCenter: true,
    hasPokeMart: true,
    badgeId: 'rainbow-badge',
    gymLeaderZh: '莉佳',
    recommendedLevel: 29,
    encounters: [
      { speciesId: 37, minLevel: 18, maxLevel: 22, weight: 30 }, // 六尾
      { speciesId: 58, minLevel: 18, maxLevel: 22, weight: 30 }, // 卡蒂狗
      { speciesId: 69, minLevel: 18, maxLevel: 22, weight: 25 }, // 喇叭芽
      { speciesId: 133, minLevel: 25, maxLevel: 25, weight: 15 }, // 伊布
    ],
    connectedZones: ['cerulean-city', 'vermilion-city', 'lavender-town', 'saffron-city'],
  },
  {
    id: 'lavender-town',
    nameZh: '紫苑镇',
    nameEn: 'Lavender Town',
    kind: 'dungeon',
    descriptionZh: '飘荡着神秘旋律的宁静小镇，宝可梦塔内栖息着幽灵属性小精灵。',
    hasPokeCenter: true,
    hasPokeMart: true,
    recommendedLevel: 30,
    encounters: [
      { speciesId: 92, minLevel: 18, maxLevel: 24, weight: 55 }, // 鬼斯
      { speciesId: 93, minLevel: 24, maxLevel: 27, weight: 20 }, // 鬼斯通
      { speciesId: 104, minLevel: 20, maxLevel: 24, weight: 25 }, // 卡拉卡拉
    ],
    connectedZones: ['vermilion-city', 'celadon-city', 'saffron-city', 'fuchsia-city'],
  },
  {
    id: 'saffron-city',
    nameZh: '金黄市',
    nameEn: 'Saffron City',
    kind: 'gym',
    descriptionZh: '关都中心的摩天都市，西尔佛公司总部与超能力女王娜姿的道馆矗立于此。',
    hasPokeCenter: true,
    hasPokeMart: true,
    badgeId: 'marsh-badge',
    gymLeaderZh: '娜姿',
    recommendedLevel: 40,
    encounters: [
      { speciesId: 64, minLevel: 28, maxLevel: 34, weight: 35 }, // 勇基拉
      { speciesId: 96, minLevel: 26, maxLevel: 32, weight: 35 }, // 催眠貘
      { speciesId: 122, minLevel: 30, maxLevel: 34, weight: 15 }, // 魔墙人偶
      { speciesId: 106, minLevel: 30, maxLevel: 32, weight: 15 }, // 飞腿郎
    ],
    connectedZones: ['celadon-city', 'lavender-town', 'fuchsia-city'],
  },
  {
    id: 'fuchsia-city',
    nameZh: '浅红市',
    nameEn: 'Fuchsia City',
    kind: 'gym',
    descriptionZh: '野生原野区所在地，忍者馆主阿桔擅长剧毒与忍术战术。',
    hasPokeCenter: true,
    hasPokeMart: true,
    badgeId: 'soul-badge',
    gymLeaderZh: '阿桔',
    recommendedLevel: 42,
    encounters: [
      { speciesId: 111, minLevel: 28, maxLevel: 34, weight: 25 }, // 独角犀牛
      { speciesId: 123, minLevel: 28, maxLevel: 33, weight: 20 }, // 飞天螳螂
      { speciesId: 128, minLevel: 28, maxLevel: 33, weight: 20 }, // 肯泰罗
      { speciesId: 113, minLevel: 26, maxLevel: 30, weight: 15 }, // 吉利蛋
      { speciesId: 147, minLevel: 25, maxLevel: 30, weight: 20 }, // 迷你龙
    ],
    connectedZones: ['lavender-town', 'saffron-city', 'cinnabar-island'],
  },
  {
    id: 'cinnabar-island',
    nameZh: '红莲岛',
    nameEn: 'Cinnabar Island',
    kind: 'gym',
    descriptionZh: '火山与研究所并存的南方孤岛，夏伯在此守护烈焰深红徽章。',
    hasPokeCenter: true,
    hasPokeMart: true,
    badgeId: 'volcano-badge',
    gymLeaderZh: '夏伯',
    recommendedLevel: 46,
    encounters: [
      { speciesId: 77, minLevel: 32, maxLevel: 38, weight: 30 }, // 小火马
      { speciesId: 126, minLevel: 34, maxLevel: 38, weight: 25 }, // 鸭嘴火兽
      { speciesId: 88, minLevel: 32, maxLevel: 36, weight: 25 }, // 臭泥
      { speciesId: 109, minLevel: 32, maxLevel: 36, weight: 20 }, // 瓦斯弹
    ],
    connectedZones: ['fuchsia-city', 'viridian-city'],
  },
  {
    id: 'indigo-plateau',
    nameZh: '石英高原',
    nameEn: 'Indigo Plateau',
    kind: 'league',
    descriptionZh: '关都宝可梦联盟的最高殿堂，通过冠军之路后将迎战四天王与冠军。',
    hasPokeCenter: true,
    hasPokeMart: true,
    recommendedLevel: 58,
    encounters: [
      { speciesId: 67, minLevel: 42, maxLevel: 48, weight: 25 }, // 豪力
      { speciesId: 75, minLevel: 42, maxLevel: 48, weight: 25 }, // 隆隆石
      { speciesId: 95, minLevel: 44, maxLevel: 48, weight: 20 }, // 大岩蛇
      { speciesId: 112, minLevel: 45, maxLevel: 50, weight: 15 }, // 钻角犀兽
      { speciesId: 148, minLevel: 45, maxLevel: 50, weight: 15 }, // 哈克龙
    ],
    connectedZones: ['viridian-city'],
  },
] as const;

export const KANTO_ZONES_BY_ID: Readonly<Record<string, KantoZone>> = Object.fromEntries(
  KANTO_ZONES.map((z) => [z.id, z]),
);

export function getKantoZone(id: string): KantoZone {
  const zone = KANTO_ZONES_BY_ID[id];
  if (!zone) {
    throw new Error(`Unknown Kanto zone id: "${id}"`);
  }
  return zone;
}

/**
 * Rolls a wild encounter from a zone's weighted encounter table.
 */
export function rollWildEncounter(
  zoneOrId: KantoZone | string,
  rng: RngFn = Math.random,
): { readonly speciesId: number; readonly level: number } | null {
  const zone = typeof zoneOrId === 'string' ? getKantoZone(zoneOrId) : zoneOrId;
  if (zone.encounters.length === 0) return null;

  const totalWeight = zone.encounters.reduce((sum, e) => sum + e.weight, 0);
  let cursor = rng() * totalWeight;

  for (const entry of zone.encounters) {
    cursor -= entry.weight;
    if (cursor <= 0) {
      const span = Math.max(0, entry.maxLevel - entry.minLevel);
      const level = entry.minLevel + Math.floor(rng() * (span + 1));
      return { speciesId: entry.speciesId, level };
    }
  }

  const fallback = zone.encounters[zone.encounters.length - 1]!;
  return { speciesId: fallback.speciesId, level: fallback.minLevel };
}

/**
 * Mainline GB Red / Green / Yellow story chapters from Pallet Town to Indigo Plateau Champion.
 */
export const STORY_CHAPTERS: readonly StoryChapter[] = [
  {
    id: 'ch-01-pallet-starter',
    chapterNumber: 1,
    titleZh: '真新镇启程：选择最初的搭档',
    zoneId: 'pallet-town',
    summaryZh: '在大木博士研究所从妙蛙种子、小火龙、杰尼龟（或皮卡丘）中选择第一位伙伴，与劲敌展开首次对战。',
    objectiveZh: '前往大木研究所领取初始小精灵并踏上 1 号道路。',
    keyNpcsZh: ['大木博士', '青绿'],
    unlocksZones: ['pallet-town', 'route-1'],
  },
  {
    id: 'ch-02-route1-viridian',
    chapterNumber: 2,
    titleZh: '1 号道路与常磐市包裹',
    zoneId: 'route-1',
    summaryZh: '穿越 1 号道路收服野生波波、小拉达，抵达常磐市精灵中心与友好商店，帮大木博士取回包裹并获得图鉴。',
    objectiveZh: '在 1 号道路战斗历练，抵达常磐市并取得宝可梦图鉴。',
    keyNpcsZh: ['乔伊小姐', '友好商店店员'],
    unlocksZones: ['viridian-city', 'viridian-forest'],
  },
  {
    id: 'ch-03-viridian-forest',
    chapterNumber: 3,
    titleZh: '穿越常磐森林',
    zoneId: 'viridian-forest',
    summaryZh: '在茂密的常磐森林中突破捕虫少年们的挑战，寻找稀有皮卡丘并抵达深灰市。',
    objectiveZh: '穿过常磐森林并抵达深灰市。',
    keyNpcsZh: ['捕虫少年'],
    unlocksZones: ['pewter-city'],
  },
  {
    id: 'ch-04-pewter-gym',
    chapterNumber: 4,
    titleZh: '深灰道馆：岩石意志小刚',
    zoneId: 'pewter-city',
    summaryZh: '挑战深灰道馆馆主小刚的小拳石与大岩蛇，赢得第一枚徽章——灰色徽章。',
    objectiveZh: '击败馆主小刚，取得灰色徽章。',
    keyNpcsZh: ['小刚'],
    rewardBadgeZh: '灰色徽章',
    unlocksZones: ['mt-moon'],
    bossTeam: [
      { speciesId: 74, level: 12 },
      { speciesId: 95, level: 14 },
    ],
  },
  {
    id: 'ch-05-mt-moon-cerulean',
    chapterNumber: 5,
    titleZh: '月见山与华蓝道馆小霞',
    zoneId: 'cerulean-city',
    summaryZh: '在月见山击退火箭队并取得古代化石，抵达华蓝市挑战水属性馆主小霞。',
    objectiveZh: '穿过月见山并击败华蓝道馆馆主小霞，取得蓝色徽章。',
    keyNpcsZh: ['小霞', '火箭队手下'],
    rewardBadgeZh: '蓝色徽章',
    unlocksZones: ['cerulean-city', 'vermilion-city'],
    bossTeam: [
      { speciesId: 120, level: 18 },
      { speciesId: 121, level: 21 },
    ],
  },
  {
    id: 'ch-06-vermilion-gym',
    chapterNumber: 6,
    titleZh: '枯叶港与雷电中尉马志士',
    zoneId: 'vermilion-city',
    summaryZh: '登上圣特安努号学会居合斩，进入枯叶道馆迎战马志士的雷丘。',
    objectiveZh: '击败馆主马志士，取得橙色徽章。',
    keyNpcsZh: ['马志士', '圣特安努号船长'],
    rewardBadgeZh: '橙色徽章',
    unlocksZones: ['celadon-city', 'lavender-town'],
    bossTeam: [
      { speciesId: 100, level: 21 },
      { speciesId: 25, level: 18 },
      { speciesId: 26, level: 24 },
    ],
  },
  {
    id: 'ch-07-celadon-lavender',
    chapterNumber: 7,
    titleZh: '玉虹道馆与紫苑宝可梦塔',
    zoneId: 'celadon-city',
    summaryZh: '在玉虹市击败馆主莉佳并捣毁火箭队地下基地，取得西尔佛观测镜平息紫苑塔的幽灵骚动。',
    objectiveZh: '击败莉佳取得彩虹徽章，并唤醒沉睡的卡比兽。',
    keyNpcsZh: ['莉佳', '富士老人'],
    rewardBadgeZh: '彩虹徽章',
    unlocksZones: ['saffron-city', 'fuchsia-city'],
    bossTeam: [
      { speciesId: 71, level: 29 },
      { speciesId: 114, level: 24 },
      { speciesId: 45, level: 29 },
    ],
  },
  {
    id: 'ch-08-saffron-fuchsia',
    chapterNumber: 8,
    titleZh: '金黄西尔佛与浅红忍术道馆',
    zoneId: 'saffron-city',
    summaryZh: '解救西尔佛公司并获得大师球，接连挑战超能力馆主娜姿与毒系忍者阿桔。',
    objectiveZh: '取得金黄徽章与粉红徽章，学会冲浪向红莲岛进发。',
    keyNpcsZh: ['娜姿', '阿桔', '西尔佛社长'],
    rewardBadgeZh: '金黄徽章 / 粉红徽章',
    unlocksZones: ['cinnabar-island'],
    bossTeam: [
      { speciesId: 64, level: 38 },
      { speciesId: 122, level: 37 },
      { speciesId: 65, level: 43 },
    ],
  },
  {
    id: 'ch-09-cinnabar-viridian',
    chapterNumber: 9,
    titleZh: '红莲烈焰与常磐最终道馆',
    zoneId: 'cinnabar-island',
    summaryZh: '在红莲岛击败夏伯赢得深红徽章，随后重返常磐市揭开最后一位馆主坂木的真面目。',
    objectiveZh: '集齐关都全部八枚道馆徽章，开启通往石英高原的大门。',
    keyNpcsZh: ['夏伯', '坂木'],
    rewardBadgeZh: '深红徽章 / 绿色徽章',
    unlocksZones: ['indigo-plateau'],
    bossTeam: [
      { speciesId: 111, level: 45 },
      { speciesId: 51, level: 42 },
      { speciesId: 31, level: 44 },
      { speciesId: 34, level: 45 },
      { speciesId: 112, level: 50 },
    ],
  },
  {
    id: 'ch-10-indigo-champion',
    chapterNumber: 10,
    titleZh: '石英高原：关都联盟冠军之战',
    zoneId: 'indigo-plateau',
    summaryZh: '连战科拿、希巴、菊子、阿渡四天王，最终在荣耀殿堂前与劲敌青绿决出关都冠军。',
    objectiveZh: '击败四天王与冠军青绿，登录宝可梦名人堂！',
    keyNpcsZh: ['科拿', '希巴', '菊子', '阿渡', '冠军青绿'],
    rewardBadgeZh: '关都冠军',
    unlocksZones: ['indigo-plateau'],
    bossTeam: [
      { speciesId: 18, level: 61 },
      { speciesId: 65, level: 59 },
      { speciesId: 112, level: 61 },
      { speciesId: 130, level: 61 },
      { speciesId: 59, level: 63 },
      { speciesId: 6, level: 65 },
    ],
  },
] as const;
