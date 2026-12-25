import { Head, Link, useForm } from '@inertiajs/react';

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

const input = 'mt-1 w-full rounded-md border border-zinc-300 p-2';

export default function Edit({
    application,
    name,
    email,
    majors,
}: {
    application: Application | null;
    name: string;
    email: string;
    majors: string[];
}) {
    const { data, setData, patch, processing, errors } = useForm({
        name: application?.name ?? name,
        email: application?.email ?? email,
        nim: application?.nim ?? '',
        major: application?.major ?? '',
        age: application ? String(application.age) : '',
        gender: application?.gender ?? '',
        location: application?.location ?? '',
        semester: application ? String(application.semester) : '',
        experience: application?.experience ?? '',
        skills: application?.skills ?? '',
        cv: null as File | null,
        profile_photo: null as File | null,
    });
    const deletion = useForm({ current_password: '' });

    return (
        <main className="mx-auto max-w-xl space-y-4 p-6">
            <Head title={application ? 'Edit Profil' : 'Lengkapi Profil'} />
            <h1 className="text-2xl font-semibold">{application ? 'Edit profil' : 'Lengkapi profil Anda'}</h1>
            <form
                className="space-y-4"
                onSubmit={(event) => {
                    event.preventDefault();
                    patch('/profile');
                }}
            >
                <label className="block">
                    Nama
                    <input
                        className={input}
                        value={data.name}
                        onChange={(event) => setData('name', event.target.value)}
                    />
                    {errors.name && <span className="text-sm text-red-600">{errors.name}</span>}
                </label>
                <label className="block">
                    Email
                    <input
                        className={input}
                        type="email"
                        value={data.email}
                        onChange={(event) => setData('email', event.target.value)}
                    />
                    {errors.email && <span className="text-sm text-red-600">{errors.email}</span>}
                </label>
                <label className="block">
                    NIM
                    <input
                        className={input}
                        value={data.nim}
                        onChange={(event) => setData('nim', event.target.value)}
                    />
                    {errors.nim && <span className="text-sm text-red-600">{errors.nim}</span>}
                </label>
                <label className="block">
                    Jurusan
                    <select
                        className={input}
                        value={data.major}
                        onChange={(event) => setData('major', event.target.value)}
                    >
                        <option value="">Pilih jurusan</option>
                        {majors.map((major) => (
                            <option key={major}>{major}</option>
                        ))}
                    </select>
                    {errors.major && <span className="text-sm text-red-600">{errors.major}</span>}
                </label>
                <label className="block">
                    Umur
                    <input
                        className={input}
                        type="number"
                        value={data.age}
                        onChange={(event) => setData('age', event.target.value)}
                    />
                    {errors.age && <span className="text-sm text-red-600">{errors.age}</span>}
                </label>
                <label className="block">
                    Gender
                    <select
                        className={input}
                        value={data.gender}
                        onChange={(event) => setData('gender', event.target.value)}
                    >
                        <option>Laki-laki</option>
                        <option>Perempuan</option>
                    </select>
                    {errors.gender && <span className="text-sm text-red-600">{errors.gender}</span>}
                </label>
                <label className="block">
                    Lokasi
                    <input
                        className={input}
                        value={data.location}
                        onChange={(event) => setData('location', event.target.value)}
                    />
                    {errors.location && <span className="text-sm text-red-600">{errors.location}</span>}
                </label>
                <label className="block">
                    Semester
                    <input
                        className={input}
                        type="number"
                        value={data.semester}
                        onChange={(event) => setData('semester', event.target.value)}
                    />
                    {errors.semester && <span className="text-sm text-red-600">{errors.semester}</span>}
                </label>
                <label className="block">
                    Pengalaman kerja
                    <textarea
                        className={input}
                        value={data.experience}
                        onChange={(event) => setData('experience', event.target.value)}
                    />
                    {errors.experience && <span className="text-sm text-red-600">{errors.experience}</span>}
                </label>
                <label className="block">
                    Skills
                    <textarea
                        className={input}
                        value={data.skills}
                        onChange={(event) => setData('skills', event.target.value)}
                    />
                    {errors.skills && <span className="text-sm text-red-600">{errors.skills}</span>}
                </label>
                <label className="block">
                    {application ? 'Ganti CV (PDF, maks. 5 MB)' : 'CV (PDF, maks. 5 MB)'}
                    <input
                        className={input}
                        type="file"
                        accept="application/pdf"
                        required={!application}
                        onChange={(event) => setData('cv', event.target.files?.[0] ?? null)}
                    />
                    {errors.cv && <span className="text-sm text-red-600">{errors.cv}</span>}
                </label>
                <label className="block">
                    Foto profil (maks. 2 MB)
                    <input
                        className={input}
                        type="file"
                        accept="image/*"
                        onChange={(event) => setData('profile_photo', event.target.files?.[0] ?? null)}
                    />
                    {errors.profile_photo && <span className="text-sm text-red-600">{errors.profile_photo}</span>}
                </label>
                <div className="flex gap-4">
                    <button className="rounded-md bg-blue-700 px-4 py-2 text-white" disabled={processing}>
                        Simpan perubahan
                    </button>
                    {application && (
                        <Link href="/profile" className="self-center underline">
                            Batal
                        </Link>
                    )}
                </div>
            </form>
            {!application && (
                <section className="space-y-3 border-t pt-5">
                    <h2 className="text-xl font-semibold text-red-700">Hapus akun</h2>
                    <label className="block">
                        Masukkan password untuk mengonfirmasi
                        <input
                            className={input}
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
            )}
        </main>
    );
}
