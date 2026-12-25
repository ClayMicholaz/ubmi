import { Head, Link, useForm } from '@inertiajs/react';

const input = 'mt-1 w-full rounded-md border border-zinc-300 p-2';

export default function Signup() {
    const { data, setData, post, processing, errors } = useForm({
        name: '',
        username: '',
        email: '',
        password: '',
        password_confirmation: '',
    });

    return (
        <main className="mx-auto max-w-md space-y-4 p-6">
            <Head title="Daftar akun" />
            <h1 className="text-2xl font-semibold">Buat akun UBMI</h1>
            <p>Setelah masuk, lengkapi NIM dan data profil melalui pengaturan profil.</p>
            <form
                className="space-y-4"
                onSubmit={(event) => {
                    event.preventDefault();
                    post('/signup');
                }}
            >
                <label className="block">
                    Nama
                    <input
                        className={input}
                        autoComplete="name"
                        value={data.name}
                        onChange={(event) => setData('name', event.target.value)}
                    />
                    {errors.name && <span className="text-sm text-red-600">{errors.name}</span>}
                </label>
                <label className="block">
                    Username
                    <input
                        className={input}
                        autoComplete="username"
                        value={data.username}
                        onChange={(event) => setData('username', event.target.value)}
                    />
                    {errors.username && <span className="text-sm text-red-600">{errors.username}</span>}
                </label>
                <label className="block">
                    Email
                    <input
                        className={input}
                        type="email"
                        autoComplete="email"
                        value={data.email}
                        onChange={(event) => setData('email', event.target.value)}
                    />
                    {errors.email && <span className="text-sm text-red-600">{errors.email}</span>}
                </label>
                <label className="block">
                    Password
                    <input
                        className={input}
                        type="password"
                        autoComplete="new-password"
                        value={data.password}
                        onChange={(event) => setData('password', event.target.value)}
                    />
                    {errors.password && <span className="text-sm text-red-600">{errors.password}</span>}
                </label>
                <label className="block">
                    Ulangi password
                    <input
                        className={input}
                        type="password"
                        autoComplete="new-password"
                        value={data.password_confirmation}
                        onChange={(event) => setData('password_confirmation', event.target.value)}
                    />
                    {errors.password_confirmation && (
                        <span className="text-sm text-red-600">{errors.password_confirmation}</span>
                    )}
                </label>
                <button className="rounded-md bg-blue-700 px-4 py-2 text-white" disabled={processing}>
                    Daftar
                </button>
            </form>
            <Link href="/login" className="underline">
                Sudah punya akun? Masuk
            </Link>
        </main>
    );
}
