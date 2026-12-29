import { Head, Link } from '@inertiajs/react';
import { useState } from 'react';

interface Props {
    username: string | null;
}

export default function HomePage({ username }: Props) {
    const [menuOpen, setMenuOpen] = useState(false);
    const initials =
        username
            ?.trim()
            .split(/\s+/)
            .slice(0, 2)
            .map((part) => part[0])
            .join('')
            .toUpperCase() || 'U';

    return (
        <>
            <Head title="Home | UBMI" />
            <div className="min-h-svh bg-[#f7f5f2] text-zinc-950">
                <header className="sticky top-0 z-20 w-full bg-[#5e0011]">
                    <nav aria-label="Navigasi utama" className="relative flex h-20 w-full items-center pl-5 sm:pl-8">
                        <Link
                            href="/"
                            aria-label="UBMI beranda"
                            className="block h-11 w-32 overflow-hidden sm:h-14 sm:w-40"
                        >
                            <img
                                src="/images/logo.png"
                                alt="UBMI"
                                className="h-full w-full object-cover object-center brightness-0 invert"
                            />
                        </Link>

                        {username ? (
                            <div
                                className="absolute"
                                style={{
                                    right: 'clamp(1.25rem, 3vw, 2rem)',
                                    top: '50%',
                                    transform: 'translateY(-50%)',
                                }}
                            >
                                <button
                                    type="button"
                                    aria-expanded={menuOpen}
                                    aria-haspopup="menu"
                                    aria-label={`Menu akun ${username}`}
                                    onClick={() => setMenuOpen((open) => !open)}
                                    className="flex items-center gap-3 rounded-full p-1.5 pr-3 transition hover:bg-white/10 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white"
                                >
                                    <span
                                        aria-hidden="true"
                                        className="grid size-10 place-items-center rounded-full bg-white text-sm font-bold text-[#5e0011]"
                                    >
                                        {initials}
                                    </span>
                                    <span className="hidden max-w-40 truncate text-sm font-semibold text-white sm:block">
                                        {username}
                                    </span>
                                    <svg
                                        aria-hidden="true"
                                        viewBox="0 0 20 20"
                                        fill="none"
                                        className={`size-4 text-white/80 transition-transform ${menuOpen ? 'rotate-180' : ''}`}
                                    >
                                        <path
                                            d="m5 7.5 5 5 5-5"
                                            stroke="currentColor"
                                            strokeLinecap="round"
                                            strokeLinejoin="round"
                                            strokeWidth="1.75"
                                        />
                                    </svg>
                                </button>
                                {menuOpen && (
                                    <div
                                        role="menu"
                                        aria-label="Menu akun"
                                        className="absolute mt-2 w-56 overflow-hidden rounded-xl border border-zinc-200 bg-white p-2 shadow-xl shadow-zinc-900/10"
                                        style={{ right: 0, top: '100%' }}
                                    >
                                        <p className="truncate px-3 py-2 text-xs text-zinc-500">{username}</p>
                                        <div className="my-1 border-t border-zinc-100" />
                                        <button
                                            type="button"
                                            role="menuitem"
                                            disabled
                                            className="flex w-full items-center justify-between rounded-lg px-3 py-2.5 text-left text-sm text-zinc-700 disabled:cursor-default"
                                        >
                                            <span>Profile</span>
                                            <span className="text-xs text-zinc-400">Segera hadir</span>
                                        </button>
                                        <button
                                            type="button"
                                            role="menuitem"
                                            disabled
                                            className="flex w-full items-center justify-between rounded-lg px-3 py-2.5 text-left text-sm text-zinc-700 disabled:cursor-default"
                                        >
                                            <span>Settings</span>
                                            <span className="text-xs text-zinc-400">Segera hadir</span>
                                        </button>
                                    </div>
                                )}
                            </div>
                        ) : (
                            <Link
                                href="/login"
                                className="absolute rounded-lg bg-white px-5 py-2.5 text-sm font-semibold text-[#5e0011] transition-colors hover:bg-rose-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white"
                                style={{
                                    right: 'clamp(1.25rem, 3vw, 2rem)',
                                    top: '50%',
                                    transform: 'translateY(-50%)',
                                }}
                            >
                                Login
                            </Link>
                        )}
                    </nav>
                </header>
            </div>
        </>
    );
}
