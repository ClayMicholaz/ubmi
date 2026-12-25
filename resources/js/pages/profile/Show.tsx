import { Head, Link, router, useForm } from '@inertiajs/react';

interface Application {
    name: string;
    nim: string | null;
    email: string;
    major: string;
    age: number;
    gender: string;
    location: string;
    semester: number;
    experience: string | null;
    skills: string;
}

interface SubmittedApplication {
    id: number;
    status: string;
    vacancy: { title: string; company: string; location: string };
}

export default function Show({
    application,
    profile_photo_url,
    cv_url,
    submitted_applications,
}: {
    application: Application;
    profile_photo_url: string | null;
    cv_url: string;
    submitted_applications: SubmittedApplication[];
}) {
    const deletion = useForm({ current_password: '' });
    const fields: [string, string | number | null][] = [
        ['Nama', application.name],
        ['Email', application.email],
        ['NIM', application.nim],
        ['Jurusan', application.major],
        ['Umur', application.age],
        ['Gender', application.gender],
        ['Lokasi', application.location],
        ['Semester', application.semester],
        ['Pengalaman', application.experience],
        ['Skills', application.skills],
    ];

    return (
        <main className="mx-auto max-w-2xl space-y-6 p-6">
            <Head title="Profil Pelamar" />
            <header className="flex items-center justify-between">
                <h1 className="text-2xl font-semibold">Profil pelamar</h1>
                <nav className="flex gap-4">
                    <Link href="/profile/edit" className="underline">
                        Edit profil
                    </Link>
                    <button className="underline" onClick={() => router.post('/logout')}>
                        Keluar
                    </button>
                </nav>
            </header>
            {profile_photo_url && (
                <img className="h-28 w-28 rounded-full object-cover" src={profile_photo_url} alt="Foto profil" />
            )}
            <dl className="grid gap-3 sm:grid-cols-2">
                {fields.map(([label, value]) => (
                    <div key={label}>
                        <dt className="text-sm text-zinc-500">{label}</dt>
                        <dd>{value ?? '-'}</dd>
                    </div>
                ))}
            </dl>
            <a href={cv_url} target="_blank" rel="noreferrer" className="underline">
                Lihat CV
            </a>

            <section className="space-y-3">
                <h2 className="text-xl font-semibold">Pengajuan lowongan</h2>
                {submitted_applications.length === 0 && <p>Belum ada lowongan yang diajukan.</p>}
                {submitted_applications.map((item) => (
                    <article key={item.id} className="flex items-start justify-between gap-4 rounded-lg border p-4">
                        <div>
                            <h3 className="font-semibold">{item.vacancy.title}</h3>
                            <p>
                                {item.vacancy.company} · {item.vacancy.location}
                            </p>
                            <p className="text-sm">Status: {item.status === 'pending' ? 'Menunggu' : 'Dibatalkan'}</p>
                        </div>
                        {item.status === 'pending' && (
                            <button
                                className="text-red-700 underline"
                                onClick={() => router.delete(`/profile/applications/${item.id}`)}
                            >
                                Batalkan
                            </button>
                        )}
                    </article>
                ))}
                <Link href="/register/recommendations" className="underline">
                    Lihat rekomendasi lowongan
                </Link>
            </section>

            <section className="space-y-3 border-t pt-5">
                <h2 className="text-xl font-semibold text-red-700">Hapus akun</h2>
                <p>Profil dan seluruh pengajuan lowongan terkait akan dihapus. Tindakan ini tidak dapat dibatalkan.</p>
                <label className="block">
                    Masukkan password untuk mengonfirmasi
                    <input
                        className="mt-1 w-full rounded-md border p-2"
                        type="password"
                        value={deletion.data.current_password}
                        onChange={(event) => deletion.setData('current_password', event.target.value)}
                    />
                    {deletion.errors.current_password && (
                        <span className="text-sm text-red-600">{deletion.errors.current_password}</span>
                    )}
                </label>
                <button
                    className="rounded-md bg-red-700 px-4 py-2 text-white"
                    disabled={deletion.processing}
                    onClick={() => deletion.delete('/profile')}
                >
                    Hapus akun
                </button>
            </section>
        </main>
    );
}
