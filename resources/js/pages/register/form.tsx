import { Head, useForm } from '@inertiajs/react';

const input = 'mt-1 w-full rounded-md border border-zinc-300 bg-white p-2 text-zinc-900';

export default function Form({ majors }: { majors: string[] }) {
    const { data, setData, post, processing, errors } = useForm({
        name: '',
        major: '',
        age: '',
        gender: '',
        location: '',
        email: '',
        semester: '',
        experience: '',
        skills: '',
        cv: null as File | null,
    });

    const field = (key: Exclude<keyof typeof data, 'cv'>, label: string, type = 'text', options?: string[]) => (
        <label className="block">
            {label}
            {options ? (
                <select className={input} value={data[key]} onChange={(e) => setData(key, e.target.value)}>
                    <option value="">Pilih</option>
                    {options.map((option) => (
                        <option key={option}>{option}</option>
                    ))}
                </select>
            ) : type === 'textarea' ? (
                <textarea className={input} rows={3} value={data[key]} onChange={(e) => setData(key, e.target.value)} />
            ) : (
                <input className={input} type={type} value={data[key]} onChange={(e) => setData(key, e.target.value)} />
            )}
            {errors[key] && <span className="text-sm text-red-600">{errors[key]}</span>}
        </label>
    );

    return (
        <main className="mx-auto max-w-xl space-y-4 p-6">
            <Head title="UBMI - Register Internship" />
            <h1 className="text-2xl font-semibold">UBMI — Register Internship UBM</h1>
            <form
                className="space-y-4"
                onSubmit={(e) => {
                    e.preventDefault();
                    post('/register');
                }}
            >
                {field('name', 'Nama')}
                {field('major', 'Jurusan', 'text', majors)}
                {field('age', 'Umur', 'number')}
                {field('gender', 'Gender', 'text', ['Laki-laki', 'Perempuan'])}
                {field('location', 'Lokasi')}
                {field('email', 'Email', 'email')}
                {field('semester', 'Semester yang sedang dijalani', 'number')}
                {field('experience', 'Pengalaman kerja', 'textarea')}
                {field('skills', 'Skills', 'textarea')}
                <label className="block">
                    CV (PDF, maks. 5 MB)
                    <input
                        className={input}
                        type="file"
                        accept="application/pdf"
                        onChange={(e) => setData('cv', e.target.files?.[0] ?? null)}
                    />
                    {errors.cv && <span className="text-sm text-red-600">{errors.cv}</span>}
                </label>
                <button
                    className="rounded-md bg-blue-700 px-4 py-2 text-white disabled:opacity-50"
                    disabled={processing}
                >
                    Lanjut ke konfirmasi
                </button>
            </form>
        </main>
    );
}