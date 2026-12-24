import { Head } from '@inertiajs/react';

interface Recommendation {
    vacancy: { id: number; title: string; company: string; location: string; description: string };
    reason: string;
}

export default function Recommendations({ recommendations }: { recommendations: Recommendation[] }) {
    return (
        <main className="mx-auto max-w-xl space-y-4 p-6">
            <Head title="Rekomendasi Lowongan" />
            <h1 className="text-2xl font-semibold">Lowongan yang cocok</h1>
            {recommendations.length === 0 && <p>Belum ada lowongan yang cocok untuk jurusan Anda.</p>}
            {recommendations.map(({ vacancy, reason }) => (
                <article key={vacancy.id} className="rounded-lg border border-zinc-300 p-4">
                    <h2 className="font-semibold">{vacancy.title}</h2>
                    <p className="text-sm text-zinc-500">
                        {vacancy.company} · {vacancy.location}
                    </p>
                    <p>{vacancy.description}</p>
                    <p className="mt-2 text-sm">{reason}</p>
                </article>
            ))}
        </main>
    );
}