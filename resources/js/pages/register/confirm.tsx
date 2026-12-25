import { Head, Link, useForm } from '@inertiajs/react';

const labels = {
    name: 'Nama',
    nim: 'NIM',
    major: 'Jurusan',
    age: 'Umur',
    gender: 'Gender',
    location: 'Lokasi',
    email: 'Email',
    semester: 'Semester',
    experience: 'Pengalaman kerja',
    skills: 'Skills',
};

export default function Confirm({ application }: { application: Record<keyof typeof labels, string | number | null> }) {
    const { post, processing } = useForm({});

    return (
        <main className="mx-auto max-w-xl space-y-4 p-6">
            <Head title="Konfirmasi Data" />
            <h1 className="text-2xl font-semibold">Periksa data Anda</h1>
            <dl className="space-y-2">
                {(Object.keys(labels) as (keyof typeof labels)[]).map((key) => (
                    <div key={key}>
                        <dt className="text-sm text-zinc-500">{labels[key]}</dt>
                        <dd className="whitespace-pre-wrap">{application[key] ?? '-'}</dd>
                    </div>
                ))}
            </dl>
            <p>CV sudah terunggah.</p>
            <div className="flex items-center gap-4">
                <button
                    className="rounded-md bg-blue-700 px-4 py-2 text-white disabled:opacity-50"
                    disabled={processing}
                    onClick={() => post('/register/confirmation')}
                >
                    {processing ? 'AI sedang menyaring…' : 'Konfirmasi'}
                </button>
                <Link href="/profile/edit" className="underline">
                    Edit profil
                </Link>
                <Link href="/profile" className="underline">
                    Profil
                </Link>
            </div>
        </main>
    );
}
