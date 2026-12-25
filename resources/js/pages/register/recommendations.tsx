import { Head, Link, router } from '@inertiajs/react';

interface Recommendation {
    vacancy: { id: number; title: string; company: string; location: string; description: string };
    reason: string;
    application_id: number | null;
    application_status: string | null;
}

export default function Recommendations({ recommendations }: { recommendations: Recommendation[] }) {
    return (
        <main className="mx-auto max-w-xl space-y-4 p-6">
            <Head title="Rekomendasi Lowongan" />
            <header className="flex items-center justify-between">
                <h1 className="text-2xl font-semibold">Lowongan yang cocok</h1>
                <Link href="/profile" className="underline">
                    Profil dan pengajuan
                </Link>
            </header>
            {recommendations.length === 0 && <p>Belum ada lowongan yang cocok untuk jurusan Anda.</p>}
            {recommendations.map(({ vacancy, reason, application_id, application_status }) => (
                <article key={vacancy.id} className="rounded-lg border border-zinc-300 p-4">
                    <h2 className="font-semibold">{vacancy.title}</h2>
                    <p className="text-sm text-zinc-500">
                        {vacancy.company} · {vacancy.location}
                    </p>
                    <p>{vacancy.description}</p>
                    <p className="mt-2 text-sm">{reason}</p>
                    {application_status === 'pending' ? (
                        <button
                            className="mt-3 text-red-700 underline"
                            onClick={() => router.delete(`/profile/applications/${application_id}`)}
                        >
                            Batalkan pengajuan
                        </button>
                    ) : (
                        <button
                            className="mt-3 rounded-md bg-blue-700 px-4 py-2 text-white"
                            onClick={() => router.post(`/register/recommendations/${vacancy.id}/application`)}
                        >
                            {application_status === 'withdrawn' ? 'Ajukan kembali' : 'Ajukan lowongan ini'}
                        </button>
                    )}
                </article>
            ))}
        </main>
    );
}
