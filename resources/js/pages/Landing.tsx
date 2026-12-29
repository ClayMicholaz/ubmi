import { Head, Link } from '@inertiajs/react';
import { useRef } from 'react';
import { useMagnetic } from 'use-magnetic';

export default function LandingPage() {
    const buttonRef = useRef<HTMLAnchorElement>(null);
    useMagnetic(buttonRef, {
        strength: 0.3,
        range: 200,
        ease: 0.1,
        maxDisplacement: 60,
        triggerArea: 'parent',
        respectMotionPreference: false,
    });

    return (
        <>
            <Head title="Find Your Next Internship" />
            <main className="relative isolate min-h-svh overflow-hidden bg-stone-50 text-zinc-950">
                <img
                    src="/images/landingpage_background.jpeg"
                    alt=""
                    aria-hidden="true"
                    className="absolute inset-0 h-full w-full object-cover object-center [@media(max-height:31.25rem)]:object-top"
                />
                <div
                    aria-hidden="true"
                    className="absolute inset-0 bg-gradient-to-b from-white/20 via-transparent to-white/10"
                />
                <div className="absolute right-4 top-4 z-30 flex items-center gap-3 sm:right-7 sm:top-6 sm:gap-4">
                    <Link
                        href="/login"
                        className="rounded-lg border border-[#5e0011] bg-white/90 px-4 py-2 text-sm font-semibold text-[#5e0011] shadow-sm transition-colors hover:bg-[#5e0011] hover:text-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[#5e0011] sm:px-5 sm:py-2.5 sm:text-base"
                    >
                        Login
                    </Link>
                    <Link href="/" aria-label="UBMI home" className="block h-11 w-32 overflow-hidden sm:h-14 sm:w-40">
                        <img src="/images/logo.png" alt="" className="h-full w-full object-cover object-center" />
                    </Link>
                </div>
                <header className="absolute left-1/2 top-[16%] z-10 w-full max-w-7xl -translate-x-1/2 px-6 text-left sm:top-[10%] lg:px-12">
                    <div className="max-w-2xl">
                        <p className="text-xs font-semibold uppercase tracking-[0.28em] text-[#5e0011] sm:text-sm">
                            Your next chapter starts here
                        </p>
                        <h1 className="mt-4 font-serif text-4xl leading-[1.05] tracking-tight text-zinc-950 sm:text-5xl md:text-6xl">
                            Find an internship that <span className="text-[#5e0011]">moves you forward.</span>
                        </h1>
                        <p className="mt-5 max-w-xl text-base leading-relaxed text-zinc-700 sm:text-lg">
                            Explore opportunities, discover your direction, and take the first step toward what comes
                            next.
                        </p>
                    </div>
                </header>
                <div className="absolute left-1/2 top-[60%] z-20 grid h-44 w-[calc(100%-2rem)] max-w-80 -translate-x-1/2 -translate-y-1/2 place-items-center [@media(max-height:31.25rem)]:top-[87%]">
                    <Link
                        ref={buttonRef}
                        href="/home"
                        className="group inline-flex max-w-full items-center justify-center gap-2 rounded-xl border-2 border-black bg-[#5e0011] px-5 py-3 font-display text-lg font-semibold tracking-wide text-white shadow-[0_4px_14px_rgba(0,0,0,0.28)] transition-[background-color,box-shadow] duration-200 ease-out will-change-transform hover:bg-[#330000] hover:shadow-[0_8px_20px_rgba(0,0,0,0.32)] focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-black sm:gap-3 sm:px-7 sm:py-3.5 sm:text-xl"
                    >
                        <span>Explore internships</span>
                        <svg
                            aria-hidden="true"
                            viewBox="0 0 20 20"
                            fill="none"
                            className="size-5 transition-transform duration-200 group-hover:translate-x-1"
                        >
                            <path
                                d="M3.5 10h12m-5-5 5 5-5 5"
                                stroke="currentColor"
                                strokeLinecap="round"
                                strokeLinejoin="round"
                                strokeWidth="1.75"
                            />
                        </svg>
                    </Link>
                </div>
            </main>
        </>
    );
}
