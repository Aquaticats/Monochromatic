import type { Label, } from '../labels-types.ts';

/**
 Chinese label table.
 */
const zh: Record<Label, string> = {
  siteName: 'Aquaticat',
  siteDescription: '用设计改变世界',
  chooseALang: '语言选择',
  searchPlaceholder: '搜索关键词，话题，或文段',
  searchNoResults: '没有页面符合这次搜索。',
  searchFailed: '无法加载搜索索引，请重试。',
  postNotInLang: '无该语言的页面',
  postNotInLangBody: '这篇文章有以下语言的版本，请选择一种阅读：',
  notFoundTitle: '找不到页面',
  notFoundBody: '这个站点上没有该页面。它可能已经改名或被删除。',
  interestingSitesTitle: '有趣的网站',
  interestingSitesIntro: '其他值得一看的网站。',
  themeToggle: '反转主题',
  langSwitcher: '切换语言',
  published: '发布',
  updated: '更新',
  brandImageAlt: '头像',
  alertCaution: '注意',
  alertImportant: '重要',
  alertNote: '说明',
  alertTip: '提示',
  alertWarning: '警告',
  verdictCorrect: '正确',
  verdictWrong: '不是这个',
};

export default zh;
