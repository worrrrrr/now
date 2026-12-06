import {
	Binary,
	Calculator,
	Equal,
	Fingerprint,
	Grid2X2,
	Hash,
	Layers,
	MoonStar,
	Orbit,
	Sun,
	TrendingUp
} from '@lucide/svelte';
import type { Component } from 'svelte';

export function domainIcon(domain: string | undefined): Component {
	return domain === 'astro' ? Orbit : Calculator;
}

export function toolIcon(name: string | undefined): Component {
	switch (name) {
		case 'calc.eval':
			return Calculator;
		case 'calc.simplify':
			return Grid2X2;
		case 'calc.expand':
			return Grid2X2;
		case 'calc.factor':
			return Grid2X2;
		case 'calc.solve':
			return Equal;
		case 'calc.diff':
			return TrendingUp;
		case 'calc.factorint':
			return Hash;
		case 'calc.modpow':
			return Binary;
		case 'calc.binomial':
		case 'calc.factorial':
		case 'calc.totient':
		case 'calc.divisors':
			return Hash;
		case 'astro.western':
			return Sun;
		case 'astro.vedic':
			return MoonStar;
		case 'astro.bazi':
			return Layers;
		case 'astro.hd':
			return Fingerprint;
		default:
			return Calculator;
	}
}

export function trackLabel(track: string | undefined): string {
	switch (track) {
		case 'western':
			return 'Western';
		case 'vedic':
			return 'Vedic';
		case 'bazi':
			return 'BaZi';
		case 'human_design':
			return 'Human Design';
		default:
			return track ?? 'Chart';
	}
}

export function planetGlyph(body: string): string {
	const glyphs: Record<string, string> = {
		Sun: '☉',
		Moon: '☽',
		Mercury: '☿',
		Venus: '♀',
		Mars: '♂',
		Jupiter: '♃',
		Saturn: '♄',
		Uranus: '♅',
		Neptune: '♆',
		Pluto: '♇',
		Rahu: '☊',
		Ketu: '☋'
	};
	return glyphs[body] ?? '✦';
}
