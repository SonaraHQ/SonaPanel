import { de } from './locales/de';
import { en } from './locales/en';
import { es } from './locales/es';
import { fr } from './locales/fr';
import { it } from './locales/it';
import { nl } from './locales/nl';
import { pl } from './locales/pl';
import { pt } from './locales/pt';

/* A language that misses a sentence does not compile */
export type Text = typeof en;

export const languages: Record<string, Text> = { de, en, es, fr, it, nl, pl, pt };
